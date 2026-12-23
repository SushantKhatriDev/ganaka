use ganaka_core::error::CalcError;
use ganaka_core::eval::EvalContext;

pub fn eval_expression(input: &str) -> Result<String, CalcError> {
    let ctx = EvalContext::default();
    let val = ganaka_core::evaluate_str(input, '.', &ctx)?;
    Ok(format!("{val:?}"))
}
