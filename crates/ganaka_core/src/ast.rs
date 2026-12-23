use crate::number::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AngleMode {
    Deg,
    Rad,
    Grad,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Negate,
    Factorial,
    Reciprocal,
    Square,
    Cube,
    Percent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    NthRoot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FuncName {
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Ln,
    Log10,
    Exp,
    TenPow,
    Sqrt,
    Cbrt,
    Abs,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExprNode {
    Literal(Value),
    Pi,
    E,
    Ans,
    Memory,
    Unary {
        op: UnaryOp,
        expr: Box<ExprNode>,
    },
    Binary {
        op: BinaryOp,
        left: Box<ExprNode>,
        right: Box<ExprNode>,
    },
    Func {
        name: FuncName,
        arg: Box<ExprNode>,
    },
}
