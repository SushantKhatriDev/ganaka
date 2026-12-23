use ganaka_core::error::CalcError;
use ganaka_core::eval::EvalContext;
use ganaka_core::evaluate_and_format;
use ganaka_core::format::{DisplayMode, FormatOptions, format_f64, format_value};
use ganaka_core::number::Value;
use num_bigint::BigInt;
use num_rational::BigRational;

#[test]
fn norm1_and_norm2_thresholds() {
    // 0.001 has exp10 = -3: scientific in Norm1 (exp10 < -2), normal in Norm2 (exp10 >= -9)
    let norm1_opts = FormatOptions {
        display_mode: DisplayMode::Norm1,
        decimal_mark: '.',
        allow_fractions: false,
    };
    let norm2_opts = FormatOptions {
        display_mode: DisplayMode::Norm2,
        decimal_mark: '.',
        allow_fractions: false,
    };

    assert_eq!(format_f64(0.001, norm1_opts), "1e-3");
    assert_eq!(format_f64(0.001, norm2_opts), "0.001");
}

#[test]
fn round_half_to_even_and_sci_mode() {
    let sci3 = FormatOptions {
        display_mode: DisplayMode::Sci(3),
        decimal_mark: '.',
        allow_fractions: false,
    };

    // Exact decimal ties via Value::Exact: 1.225 -> 1.22e0 (even), 1.235 -> 1.24e0 (even)
    let tie_even = Value::Exact(BigRational::new(BigInt::from(1225), BigInt::from(1000)));
    let tie_odd_up = Value::Exact(BigRational::new(BigInt::from(1235), BigInt::from(1000)));
    assert_eq!(format_value(&tie_even, sci3), "1.22e0");
    assert_eq!(format_value(&tie_odd_up, sci3), "1.24e0");
}

#[test]
fn fraction_display_and_comma_mark() {
    let r = Value::Exact(BigRational::new(BigInt::from(2), BigInt::from(3)));
    let frac_opts = FormatOptions {
        display_mode: DisplayMode::Norm1,
        decimal_mark: '.',
        allow_fractions: true,
    };
    assert_eq!(format_value(&r, frac_opts), "2/3");

    let cxx = EvalContext::default();
    let comma_opts = FormatOptions {
        display_mode: DisplayMode::Norm1,
        decimal_mark: ',',
        allow_fractions: false,
    };
    let out: Result<String, CalcError> = evaluate_and_format("1 / 4", &cxx, comma_opts);
    assert_eq!(out.unwrap(), "0,25");
}
