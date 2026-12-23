pub mod ast;
pub mod error;
pub mod eval;
pub mod format;
pub mod lexer;
pub mod number;
pub mod parser;

use crate::ast::ExprNode;
use crate::error::CalcError;
use crate::eval::{EvalContext, eval};
use crate::format::{FormatOptions, format_value};
use crate::lexer::tokenize;
use crate::number::Value;
use crate::parser::Parser;

pub fn parse(input: &str, decimal_mark: char) -> Result<ExprNode, CalcError> {
    let tokens = tokenize(input, decimal_mark)?;
    let mut parser = Parser::new(tokens);
    parser.parse_expr()
}

pub fn evaluate_str(
    input: &str,
    decimal_mark: char,
    ctx: &EvalContext,
) -> Result<Value, CalcError> {
    let ast = parse(input, decimal_mark)?;
    eval(&ast, ctx)
}

pub fn evaluate_and_format(
    input: &str,
    ctx: &EvalContext,
    fmt_opts: FormatOptions,
) -> Result<String, CalcError> {
    let val = evaluate_str(input, fmt_opts.decimal_mark, ctx)?;
    Ok(format_value(&val, fmt_opts))
}
