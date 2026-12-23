use ganaka_core::ast::AngleMode;
use ganaka_core::error::{CalcError, MathError, SyntaxError};
use ganaka_core::eval::EvalContext;
use ganaka_core::evaluate_str;
use ganaka_core::number::Value;
use num_bigint::BigInt;
use num_rational::BigRational;

#[test]
fn implicit_multiplication_and_precedence() {
    let ctx = EvalContext::default();
    // 1 / 2 * 3 = 3/2 in left-to-right explicit ops
    let explicit = evaluate_str("1 / 2 * 3", '.', &ctx).unwrap();
    assert_eq!(
        explicit,
        Value::Exact(BigRational::new(BigInt::from(3), BigInt::from(2)))
    );

    // -2^2 = -(2^2) = -4
    let neg_pow = evaluate_str("-2^2", '.', &ctx).unwrap();
    assert_eq!(
        neg_pow,
        Value::Exact(BigRational::from_integer(BigInt::from(-4)))
    );
}

#[test]
fn exact_deg_trig_and_errors() {
    let ctx = EvalContext {
        angle_mode: Some(AngleMode::Deg),
        ..Default::default()
    };
    let sin30 = evaluate_str("sin(30)", '.', &ctx).unwrap();
    assert_eq!(
        sin30,
        Value::Exact(BigRational::new(BigInt::from(1), BigInt::from(2)))
    );

    let div_zero = evaluate_str("1 / 0", '.', &ctx).unwrap_err();
    assert_eq!(div_zero, CalcError::Math(MathError::DivisionByZero));

    let wrong_mark = evaluate_str("1,5", '.', &ctx).unwrap_err();
    assert_eq!(wrong_mark, CalcError::Syntax(SyntaxError::WrongDecimalMark));
}
