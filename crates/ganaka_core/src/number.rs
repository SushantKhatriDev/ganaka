use num_bigint::BigInt;
use num_rational::BigRational;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Exact(BigRational),
    Approx(f64),
}

impl Value {
    pub fn from_i64(n: i64) -> Self {
        Self::Exact(BigRational::from_integer(BigInt::from(n)))
    }
}
