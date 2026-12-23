use crate::error::{CalcError, SyntaxError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    Number(String),
    Ident(String),
    Plus,
    Minus,
    Mul,
    Div,
    Caret,
    NthRoot,
    Bang,
    Reciprocal,
    Square,
    Cube,
    Percent,
    Pipe,
    LParen,
    RParen,
    Eof,
}

pub fn tokenize(input: &str, decimal_mark: char) -> Result<Vec<Token>, CalcError> {
    let other_mark = if decimal_mark == '.' { ',' } else { '.' };
    let mut tokens = Vec::new();
    let mut chars = input.char_indices().peekable();

    while let Some(&(_, ch)) = chars.peek() {
        if ch.is_whitespace() {
            chars.next();
            continue;
        }

        if ch == other_mark {
            return Err(CalcError::Syntax(SyntaxError::WrongDecimalMark));
        }

        if ch.is_ascii_digit() || ch == decimal_mark {
            let start = chars.peek().unwrap().0;
            let mut seen_decimal = ch == decimal_mark;
            let mut end = start + ch.len_utf8();
            chars.next();

            while let Some(&(idx, next_ch)) = chars.peek() {
                if next_ch == other_mark {
                    return Err(CalcError::Syntax(SyntaxError::WrongDecimalMark));
                }
                if next_ch.is_ascii_digit() {
                    end = idx + next_ch.len_utf8();
                    chars.next();
                } else if next_ch == decimal_mark {
                    if seen_decimal {
                        return Err(CalcError::Syntax(SyntaxError::UnexpectedToken));
                    }
                    seen_decimal = true;
                    end = idx + next_ch.len_utf8();
                    chars.next();
                } else {
                    break;
                }
            }

            tokens.push(Token::Number(input[start..end].to_string()));
            continue;
        }

        if ch.is_ascii_alphabetic() {
            let start = chars.peek().unwrap().0;
            let mut end = start + ch.len_utf8();
            chars.next();
            while let Some(&(idx, next_ch)) = chars.peek() {
                if next_ch.is_ascii_alphanumeric() {
                    end = idx + next_ch.len_utf8();
                    chars.next();
                } else {
                    break;
                }
            }
            tokens.push(Token::Ident(input[start..end].to_string()));
            continue;
        }

        chars.next();
        let tok = match ch {
            '+' => Token::Plus,
            '-' | '−' => Token::Minus,
            '*' | '×' => Token::Mul,
            '/' | '÷' => Token::Div,
            '^' => Token::Caret,
            'ⁿ' => {
                if let Some(&(_, '√')) = chars.peek() {
                    chars.next();
                    Token::NthRoot
                } else {
                    return Err(CalcError::Syntax(SyntaxError::UnexpectedToken));
                }
            }
            '⁻' => {
                if let Some(&(_, '¹')) = chars.peek() {
                    chars.next();
                    Token::Reciprocal
                } else {
                    return Err(CalcError::Syntax(SyntaxError::UnexpectedToken));
                }
            }
            '!' => Token::Bang,
            '²' => Token::Square,
            '³' => Token::Cube,
            '%' => Token::Percent,
            '|' => Token::Pipe,
            '(' => Token::LParen,
            ')' => Token::RParen,
            'π' => Token::Ident("pi".to_string()),
            'e' => Token::Ident("e".to_string()),
            _ => return Err(CalcError::Syntax(SyntaxError::UnexpectedToken)),
        };
        tokens.push(tok);
    }

    tokens.push(Token::Eof);
    Ok(tokens)
}
