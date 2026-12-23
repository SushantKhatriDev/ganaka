use crate::ast::{BinaryOp, ExprNode, FuncName, UnaryOp};
use crate::error::{CalcError, StackError, SyntaxError};
use crate::lexer::Token;
use crate::number::Value;
use num_bigint::BigInt;
use num_rational::BigRational;

pub const DEFAULT_MAX_DEPTH: usize = 512;

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    max_depth: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            pos: 0,
            max_depth: DEFAULT_MAX_DEPTH,
        }
    }

    pub fn parse_expr(&mut self) -> Result<ExprNode, CalcError> {
        if matches!(self.peek(), Token::Eof) {
            return Err(CalcError::Syntax(SyntaxError::EmptyExpression));
        }
        let node = self.parse_additive(0)?;
        if !matches!(self.peek(), Token::Eof) {
            return Err(CalcError::Syntax(SyntaxError::UnexpectedToken));
        }
        Ok(node)
    }

    fn peek(&self) -> &Token {
        self.tokens.get(self.pos).unwrap_or(&Token::Eof)
    }

    fn bump(&mut self) -> Token {
        let tok = self.peek().clone();
        if self.pos < self.tokens.len() {
            self.pos += 1;
        }
        tok
    }

    fn check_depth(&self, depth: usize) -> Result<(), CalcError> {
        if depth > self.max_depth {
            Err(CalcError::Stack(StackError::TooDeep))
        } else {
            Ok(())
        }
    }

    fn parse_additive(&mut self, depth: usize) -> Result<ExprNode, CalcError> {
        self.check_depth(depth)?;
        let mut left = self.parse_multiplicative(depth + 1)?;
        loop {
            let op = match self.peek() {
                Token::Plus => Some(BinaryOp::Add),
                Token::Minus => Some(BinaryOp::Sub),
                _ => None,
            };
            let Some(op) = op else { break };
            self.bump();
            let right = self.parse_multiplicative(depth + 1)?;
            left = ExprNode::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_multiplicative(&mut self, depth: usize) -> Result<ExprNode, CalcError> {
        self.check_depth(depth)?;
        let mut left = self.parse_implicit(depth + 1)?;
        loop {
            let op = match self.peek() {
                Token::Mul => Some(BinaryOp::Mul),
                Token::Div => Some(BinaryOp::Div),
                _ => None,
            };
            let Some(op) = op else { break };
            self.bump();
            let right = self.parse_implicit(depth + 1)?;
            left = ExprNode::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn starts_implicit_rhs(&self) -> bool {
        matches!(
            self.peek(),
            Token::Number(_)
                | Token::Ident(_)
                | Token::LParen
                | Token::Pipe
                | Token::Minus
        )
    }

    fn parse_implicit(&mut self, depth: usize) -> Result<ExprNode, CalcError> {
        self.check_depth(depth)?;
        let mut left = self.parse_prefix(depth + 1)?;
        while self.starts_implicit_rhs() {
            let right = self.parse_prefix(depth + 1)?;
            left = ExprNode::Binary {
                op: BinaryOp::Mul,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_prefix(&mut self, depth: usize) -> Result<ExprNode, CalcError> {
        self.check_depth(depth)?;
        if matches!(self.peek(), Token::Minus) {
            self.bump();
            let expr = self.parse_power(depth + 1)?;
            Ok(ExprNode::Unary {
                op: UnaryOp::Negate,
                expr: Box::new(expr),
            })
        } else {
            self.parse_power(depth + 1)
        }
    }

    fn parse_power(&mut self, depth: usize) -> Result<ExprNode, CalcError> {
        self.check_depth(depth)?;
        let base = self.parse_postfix(depth + 1)?;
        let op = match self.peek() {
            Token::Caret => Some(BinaryOp::Pow),
            Token::NthRoot => Some(BinaryOp::NthRoot),
            _ => None,
        };
        if let Some(op) = op {
            self.bump();
            let exp = self.parse_power(depth + 1)?;
            Ok(ExprNode::Binary {
                op,
                left: Box::new(base),
                right: Box::new(exp),
            })
        } else {
            Ok(base)
        }
    }

    fn parse_postfix(&mut self, depth: usize) -> Result<ExprNode, CalcError> {
        self.check_depth(depth)?;
        let mut expr = self.parse_primary(depth + 1)?;
        loop {
            let op = match self.peek() {
                Token::Bang => Some(UnaryOp::Factorial),
                Token::Reciprocal => Some(UnaryOp::Reciprocal),
                Token::Square => Some(UnaryOp::Square),
                Token::Cube => Some(UnaryOp::Cube),
                Token::Percent => Some(UnaryOp::Percent),
                _ => None,
            };
            let Some(op) = op else { break };
            self.bump();
            expr = ExprNode::Unary {
                op,
                expr: Box::new(expr),
            };
        }
        Ok(expr)
    }

    fn parse_primary(&mut self, depth: usize) -> Result<ExprNode, CalcError> {
        self.check_depth(depth)?;
        match self.bump() {
            Token::Number(raw) => parse_number_literal(&raw),
            Token::Ident(name) => self.parse_ident(&name, depth + 1),
            Token::LParen => {
                let inner = self.parse_additive(depth + 1)?;
                if !matches!(self.bump(), Token::RParen) {
                    return Err(CalcError::Syntax(SyntaxError::UnbalancedParen));
                }
                Ok(inner)
            }
            Token::Pipe => {
                let inner = self.parse_additive(depth + 1)?;
                if !matches!(self.bump(), Token::Pipe) {
                    return Err(CalcError::Syntax(SyntaxError::UnbalancedParen));
                }
                Ok(ExprNode::Func {
                    name: FuncName::Abs,
                    arg: Box::new(inner),
                })
            }
            _ => Err(CalcError::Syntax(SyntaxError::UnexpectedToken)),
        }
    }

    fn parse_ident(&mut self, raw_name: &str, depth: usize) -> Result<ExprNode, CalcError> {
        let lower = raw_name.to_ascii_lowercase();
        if matches!(self.peek(), Token::LParen) {
            self.bump();
            let arg = self.parse_additive(depth + 1)?;
            if !matches!(self.bump(), Token::RParen) {
                return Err(CalcError::Syntax(SyntaxError::UnbalancedParen));
            }
            let func = match lower.as_str() {
                "sin" => FuncName::Sin,
                "cos" => FuncName::Cos,
                "tan" => FuncName::Tan,
                "asin" => FuncName::Asin,
                "acos" => FuncName::Acos,
                "atan" => FuncName::Atan,
                "ln" => FuncName::Ln,
                "log" | "log10" => FuncName::Log10,
                "exp" => FuncName::Exp,
                "sqrt" => FuncName::Sqrt,
                "cbrt" => FuncName::Cbrt,
                "abs" => FuncName::Abs,
                _ => return Err(CalcError::Syntax(SyntaxError::UnexpectedToken)),
            };
            return Ok(ExprNode::Func {
                name: func,
                arg: Box::new(arg),
            });
        }

        match lower.as_str() {
            "pi" => Ok(ExprNode::Pi),
            "e" => Ok(ExprNode::E),
            "ans" => Ok(ExprNode::Ans),
            "m" => Ok(ExprNode::Memory),
            _ => Err(CalcError::Syntax(SyntaxError::UnexpectedToken)),
        }
    }
}

fn parse_number_literal(raw: &str) -> Result<ExprNode, CalcError> {
    let normalized = raw.replace(',', ".");
    if !normalized.contains('.') {
        let int_val = normalized
            .parse::<BigInt>()
            .map_err(|_| CalcError::Syntax(SyntaxError::UnexpectedToken))?;
        return Ok(ExprNode::Literal(Value::Exact(BigRational::from_integer(
            int_val,
        ))));
    }

    let mut parts = normalized.split('.');
    let int_part = parts.next().unwrap_or("");
    let frac_part = parts.next().unwrap_or("");
    if parts.next().is_some() || frac_part.is_empty() {
        return Err(CalcError::Syntax(SyntaxError::UnexpectedToken));
    }

    let digits = format!("{int_part}{frac_part}");
    let num = digits
        .parse::<BigInt>()
        .map_err(|_| CalcError::Syntax(SyntaxError::UnexpectedToken))?;
    let ten = BigInt::from(10u32);
    let denom = ten.pow(frac_part.len() as u32);
    Ok(ExprNode::Literal(Value::Exact(BigRational::new(
        num, denom,
    ))))
}
