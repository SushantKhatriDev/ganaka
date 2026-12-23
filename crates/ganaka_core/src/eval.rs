use crate::ast::{AngleMode, BinaryOp, ExprNode, FuncName, UnaryOp};
use crate::error::{CalcError, MathError};
use crate::number::Value;
use num_bigint::{BigInt, ToBigInt};
use num_rational::BigRational;
use num_traits::{Euclid, One, Signed, ToPrimitive, Zero};

pub const MAX_RATIONAL_BITS: usize = 4096;
pub const DEFAULT_FACTORIAL_LIMIT: u32 = 3000;

#[derive(Debug, Clone, Default)]
pub struct EvalContext {
    pub angle_mode: Option<AngleMode>,
    pub ans: Option<Value>,
    pub memory: Option<Value>,
    pub factorial_limit: Option<u32>,
}

impl EvalContext {
    fn angle(&self) -> AngleMode {
        self.angle_mode.unwrap_or(AngleMode::Deg)
    }

    fn fact_limit(&self) -> u32 {
        self.factorial_limit.unwrap_or(DEFAULT_FACTORIAL_LIMIT)
    }
}

pub fn eval(node: &ExprNode, ctx: &EvalContext) -> Result<Value, CalcError> {
    let raw = eval_inner(node, ctx)?;
    normalize_value(raw)
}

fn normalize_value(val: Value) -> Result<Value, CalcError> {
    match val {
        Value::Exact(r) => {
            let num_bits = r.numer().bits();
            let den_bits = r.denom().bits();
            if num_bits > MAX_RATIONAL_BITS as u64 || den_bits > MAX_RATIONAL_BITS as u64 {
                let f = rational_to_f64(&r)?;
                Ok(Value::Approx(f))
            } else {
                Ok(Value::Exact(r))
            }
        }
        Value::Approx(f) => {
            check_f64(f)?;
            Ok(Value::Approx(f))
        }
    }
}

fn check_f64(f: f64) -> Result<f64, CalcError> {
    if f.is_nan() {
        return Err(CalcError::Math(MathError::DomainError));
    }
    if f.is_infinite() {
        return Err(CalcError::Math(MathError::Overflow));
    }
    if f != 0.0 && f.abs() < 5e-324 {
        return Err(CalcError::Math(MathError::Underflow));
    }
    Ok(f)
}

fn rational_to_f64(r: &BigRational) -> Result<f64, CalcError> {
    let n = r.numer().to_f64().unwrap_or(f64::INFINITY);
    let d = r.denom().to_f64().unwrap_or(f64::INFINITY);
    if d == 0.0 {
        return Err(CalcError::Math(MathError::DivisionByZero));
    }
    let out = n / d;
    check_f64(out)
}

fn to_f64(val: &Value) -> Result<f64, CalcError> {
    match val {
        Value::Exact(r) => rational_to_f64(r),
        Value::Approx(f) => check_f64(*f),
    }
}

fn to_radians(angle: f64, mode: AngleMode) -> f64 {
    match mode {
        AngleMode::Deg => angle * core::f64::consts::PI / 180.0,
        AngleMode::Rad => angle,
        AngleMode::Grad => angle * core::f64::consts::PI / 200.0,
    }
}

fn from_radians(rad: f64, mode: AngleMode) -> f64 {
    match mode {
        AngleMode::Deg => rad * 180.0 / core::f64::consts::PI,
        AngleMode::Rad => rad,
        AngleMode::Grad => rad * 200.0 / core::f64::consts::PI,
    }
}

fn exact_deg_sin(deg: &BigInt) -> Option<BigRational> {
    let rem = deg.rem_euclid(&BigInt::from(360));
    let r = rem.to_i32()?;
    match r {
        0 | 180 => Some(BigRational::zero()),
        30 | 150 => Some(BigRational::new(BigInt::from(1), BigInt::from(2))),
        210 | 330 => Some(BigRational::new(BigInt::from(-1), BigInt::from(2))),
        _ => None,
    }
}

fn exact_deg_cos(deg: &BigInt) -> Option<BigRational> {
    let rem = deg.rem_euclid(&BigInt::from(360));
    let r = rem.to_i32()?;
    match r {
        90 | 270 => Some(BigRational::zero()),
        60 | 300 => Some(BigRational::new(BigInt::from(1), BigInt::from(2))),
        120 | 240 => Some(BigRational::new(BigInt::from(-1), BigInt::from(2))),
        _ => None,
    }
}

fn factorial_exact(n: u32) -> Result<BigRational, CalcError> {
    let mut acc = BigInt::one();
    for i in 2..=n {
        acc *= BigInt::from(i);
    }
    Ok(BigRational::from_integer(acc))
}

fn eval_inner(node: &ExprNode, ctx: &EvalContext) -> Result<Value, CalcError> {
    match node {
        ExprNode::Literal(v) => Ok(v.clone()),
        ExprNode::Pi => Ok(Value::Approx(core::f64::consts::PI)),
        ExprNode::E => Ok(Value::Approx(core::f64::consts::E)),
        ExprNode::Ans => ctx
            .ans
            .clone()
            .ok_or(CalcError::Math(MathError::DomainError)),
        ExprNode::Memory => ctx
            .memory
            .clone()
            .ok_or(CalcError::Math(MathError::DomainError)),
        ExprNode::Unary { op, expr } => {
            let inner = eval_inner(expr, ctx)?;
            match op {
                UnaryOp::Negate => match inner {
                    Value::Exact(r) => Ok(Value::Exact(-r)),
                    Value::Approx(f) => Ok(Value::Approx(check_f64(-f)?)),
                },
                UnaryOp::Reciprocal => match inner {
                    Value::Exact(r) => {
                        if r.is_zero() {
                            Err(CalcError::Math(MathError::DivisionByZero))
                        } else {
                            Ok(Value::Exact(r.recip()))
                        }
                    }
                    Value::Approx(f) => {
                        if f == 0.0 {
                            Err(CalcError::Math(MathError::DivisionByZero))
                        } else {
                            Ok(Value::Approx(check_f64(1.0 / f)?))
                        }
                    }
                },
                UnaryOp::Square => match inner {
                    Value::Exact(r) => Ok(Value::Exact(&r * &r)),
                    Value::Approx(f) => Ok(Value::Approx(check_f64(f * f)?)),
                },
                UnaryOp::Cube => match inner {
                    Value::Exact(r) => Ok(Value::Exact(&r * &r * &r)),
                    Value::Approx(f) => Ok(Value::Approx(check_f64(f * f * f)?)),
                },
                UnaryOp::Percent => match inner {
                    Value::Exact(r) => Ok(Value::Exact(r / BigInt::from(100))),
                    Value::Approx(f) => Ok(Value::Approx(check_f64(f / 100.0)?)),
                },
                UnaryOp::Factorial => match inner {
                    Value::Exact(r) => {
                        if !r.is_integer() || r.is_negative() {
                            return Err(CalcError::Math(MathError::DomainError));
                        }
                        let n = r
                            .numer()
                            .to_u32()
                            .ok_or(CalcError::Math(MathError::FactorialTooLarge))?;
                        if n > ctx.fact_limit() {
                            return Err(CalcError::Math(MathError::FactorialTooLarge));
                        }
                        Ok(Value::Exact(factorial_exact(n)?))
                    }
                    Value::Approx(_) => Err(CalcError::Math(MathError::DomainError)),
                },
            }
        }
        ExprNode::Binary { op, left, right } => {
            let l = eval_inner(left, ctx)?;
            let r = eval_inner(right, ctx)?;
            match op {
                BinaryOp::Add => match (l, r) {
                    (Value::Exact(a), Value::Exact(b)) => Ok(Value::Exact(a + b)),
                    (a, b) => Ok(Value::Approx(check_f64(to_f64(&a)? + to_f64(&b)?)?)),
                },
                BinaryOp::Sub => match (l, r) {
                    (Value::Exact(a), Value::Exact(b)) => Ok(Value::Exact(a - b)),
                    (a, b) => Ok(Value::Approx(check_f64(to_f64(&a)? - to_f64(&b)?)?)),
                },
                BinaryOp::Mul => match (l, r) {
                    (Value::Exact(a), Value::Exact(b)) => Ok(Value::Exact(a * b)),
                    (a, b) => Ok(Value::Approx(check_f64(to_f64(&a)? * to_f64(&b)?)?)),
                },
                BinaryOp::Div => match (l, r) {
                    (Value::Exact(a), Value::Exact(b)) => {
                        if b.is_zero() {
                            Err(CalcError::Math(MathError::DivisionByZero))
                        } else {
                            Ok(Value::Exact(a / b))
                        }
                    }
                    (a, b) => {
                        let rhs = to_f64(&b)?;
                        if rhs == 0.0 {
                            Err(CalcError::Math(MathError::DivisionByZero))
                        } else {
                            Ok(Value::Approx(check_f64(to_f64(&a)? / rhs)?))
                        }
                    }
                },
                BinaryOp::Pow => match (&l, &r) {
                    (Value::Exact(base), Value::Exact(exp)) if exp.is_integer() => {
                        if let Some(e_i32) = exp.numer().to_i32() {
                            if base.is_zero() && e_i32 < 0 {
                                return Err(CalcError::Math(MathError::DivisionByZero));
                            }
                            Ok(Value::Exact(base.pow(e_i32)))
                        } else {
                            let f = libm::pow(to_f64(&l)?, to_f64(&r)?);
                            Ok(Value::Approx(check_f64(f)?))
                        }
                    }
                    _ => {
                        let f = libm::pow(to_f64(&l)?, to_f64(&r)?);
                        Ok(Value::Approx(check_f64(f)?))
                    }
                },
                BinaryOp::NthRoot => {
                    let n_f = to_f64(&l)?;
                    let x_f = to_f64(&r)?;
                    if n_f == 0.0 {
                        return Err(CalcError::Math(MathError::DomainError));
                    }
                    if x_f < 0.0 {
                        let inv = 1.0 / n_f;
                        if (libm::round(inv) - inv).abs() > 1e-12 {
                            return Err(CalcError::Math(MathError::DomainError));
                        }
                        let mag = libm::pow(-x_f, inv);
                        Ok(Value::Approx(check_f64(-mag)?))
                    } else {
                        Ok(Value::Approx(check_f64(libm::pow(x_f, 1.0 / n_f))?))
                    }
                }
            }
        }
        ExprNode::Func { name, arg } => {
            let val = eval_inner(arg, ctx)?;
            let mode = ctx.angle();
            match name {
                FuncName::Sin => {
                    if mode == AngleMode::Deg
                        && let Value::Exact(ref r) = val
                        && r.is_integer()
                        && let Some(num) = r.numer().to_bigint()
                        && let Some(exact) = exact_deg_sin(&num)
                    {
                        return Ok(Value::Exact(exact));
                    }
                    let rad = to_radians(to_f64(&val)?, mode);
                    Ok(Value::Approx(check_f64(libm::sin(rad))?))
                }
                FuncName::Cos => {
                    if mode == AngleMode::Deg
                        && let Value::Exact(ref r) = val
                        && r.is_integer()
                        && let Some(num) = r.numer().to_bigint()
                        && let Some(exact) = exact_deg_cos(&num)
                    {
                        return Ok(Value::Exact(exact));
                    }
                    let rad = to_radians(to_f64(&val)?, mode);
                    Ok(Value::Approx(check_f64(libm::cos(rad))?))
                }
                FuncName::Tan => {
                    if mode == AngleMode::Deg
                        && let Value::Exact(ref r) = val
                        && r.is_integer()
                        && let Some(num) = r.numer().to_bigint()
                    {
                        let rem = num.rem_euclid(&BigInt::from(180));
                        if rem == BigInt::from(90) {
                            return Err(CalcError::Math(MathError::DomainError));
                        }
                        if rem.is_zero() {
                            return Ok(Value::Exact(BigRational::zero()));
                        }
                    }
                    let rad = to_radians(to_f64(&val)?, mode);
                    Ok(Value::Approx(check_f64(libm::tan(rad))?))
                }
                FuncName::Asin => {
                    let x = to_f64(&val)?;
                    if !(-1.0..=1.0).contains(&x) {
                        return Err(CalcError::Math(MathError::DomainError));
                    }
                    Ok(Value::Approx(check_f64(from_radians(libm::asin(x), mode))?))
                }
                FuncName::Acos => {
                    let x = to_f64(&val)?;
                    if !(-1.0..=1.0).contains(&x) {
                        return Err(CalcError::Math(MathError::DomainError));
                    }
                    Ok(Value::Approx(check_f64(from_radians(libm::acos(x), mode))?))
                }
                FuncName::Atan => {
                    let x = to_f64(&val)?;
                    Ok(Value::Approx(check_f64(from_radians(libm::atan(x), mode))?))
                }
                FuncName::Ln => {
                    let x = to_f64(&val)?;
                    if x <= 0.0 {
                        return Err(CalcError::Math(MathError::DomainError));
                    }
                    Ok(Value::Approx(check_f64(libm::log(x))?))
                }
                FuncName::Log10 => {
                    let x = to_f64(&val)?;
                    if x <= 0.0 {
                        return Err(CalcError::Math(MathError::DomainError));
                    }
                    Ok(Value::Approx(check_f64(libm::log10(x))?))
                }
                FuncName::Exp => {
                    let x = to_f64(&val)?;
                    Ok(Value::Approx(check_f64(libm::exp(x))?))
                }
                FuncName::TenPow => match val {
                    Value::Exact(r) if r.is_integer() => {
                        if let Some(e) = r.numer().to_i32() {
                            if e >= 0 {
                                let pow10 = BigInt::from(10u32).pow(e as u32);
                                Ok(Value::Exact(BigRational::from_integer(pow10)))
                            } else {
                                let pow10 = BigInt::from(10u32).pow((-e) as u32);
                                Ok(Value::Exact(BigRational::new(BigInt::one(), pow10)))
                            }
                        } else {
                            let f = libm::pow(10.0, to_f64(&Value::Exact(r))?);
                            Ok(Value::Approx(check_f64(f)?))
                        }
                    }
                    other => {
                        let f = libm::pow(10.0, to_f64(&other)?);
                        Ok(Value::Approx(check_f64(f)?))
                    }
                },
                FuncName::Sqrt => {
                    let x = to_f64(&val)?;
                    if x < 0.0 {
                        return Err(CalcError::Math(MathError::DomainError));
                    }
                    Ok(Value::Approx(check_f64(libm::sqrt(x))?))
                }
                FuncName::Cbrt => {
                    let x = to_f64(&val)?;
                    Ok(Value::Approx(check_f64(libm::cbrt(x))?))
                }
                FuncName::Abs => match val {
                    Value::Exact(r) => Ok(Value::Exact(r.abs())),
                    Value::Approx(f) => Ok(Value::Approx(check_f64(libm::fabs(f))?)),
                },
            }
        }
    }
}
