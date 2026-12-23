use crate::number::Value;
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};

pub const MAX_SIG_DIGITS: u8 = 10;
pub const MAX_FRACTION_DIGITS: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayMode {
    Norm1,
    Norm2,
    Sci(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatOptions {
    pub display_mode: DisplayMode,
    pub decimal_mark: char,
    pub allow_fractions: bool,
}

impl Default for FormatOptions {
    fn default() -> Self {
        Self {
            display_mode: DisplayMode::Norm1,
            decimal_mark: '.',
            allow_fractions: true,
        }
    }
}

pub fn format_value(val: &Value, opts: FormatOptions) -> String {
    match val {
        Value::Exact(r) => {
            if opts.allow_fractions
                && !r.is_integer()
                && fits_fraction_display(r)
            {
                let sign = if r.is_negative() { "-" } else { "" };
                let num_str = r.numer().abs().to_string();
                let den_str = r.denom().to_string();
                return format!("{sign}{num_str}/{den_str}");
            }
            if let Some(formatted) = format_exact_rational(r, opts) {
                return formatted;
            }
            let f = rational_to_approx(r);
            format_f64(f, opts)
        }
        Value::Approx(f) => format_f64(*f, opts),
    }
}

fn format_exact_rational(r: &BigRational, opts: FormatOptions) -> Option<String> {
    if r.is_zero() {
        return Some(format_zero(opts));
    }
    let neg = r.is_negative();
    let mut abs_r = r.abs();
    let ten = BigRational::from_integer(BigInt::from(10));
    let one = BigRational::from_integer(BigInt::one());
    let mut exp10: i32 = 0;

    while abs_r < one {
        abs_r = &abs_r * &ten;
        exp10 -= 1;
    }
    while abs_r >= ten {
        abs_r = &abs_r / &ten;
        exp10 += 1;
    }

    let sig_digits = match opts.display_mode {
        DisplayMode::Norm1 | DisplayMode::Norm2 => MAX_SIG_DIGITS,
        DisplayMode::Sci(n) => n.clamp(1, MAX_SIG_DIGITS),
    } as usize;

    let mut digits: Vec<u8> = Vec::with_capacity(sig_digits + 1);
    for _ in 0..=sig_digits {
        let q = abs_r.to_integer();
        let d = q.to_u8()?;
        digits.push(d);
        abs_r = (&abs_r - &BigRational::from_integer(q)) * &ten;
    }

    let has_rem = !abs_r.is_zero();
    let guard = digits[sig_digits];
    let kept = &mut digits[..sig_digits];
    let round_up = guard > 5
        || (guard == 5 && (has_rem || kept.last().copied().unwrap_or(0) % 2 == 1));

    if round_up {
        let mut carry = 1u8;
        for d in kept.iter_mut().rev() {
            let sum = *d + carry;
            if sum >= 10 {
                *d = sum - 10;
                carry = 1;
            } else {
                *d = sum;
                carry = 0;
                break;
            }
        }
        if carry > 0 {
            kept[0] = 1;
            for d in &mut kept[1..] {
                *d = 0;
            }
            exp10 += 1;
        }
    }

    let use_sci = match opts.display_mode {
        DisplayMode::Sci(_) => true,
        DisplayMode::Norm1 => exp10 < -2 || exp10 >= 10,
        DisplayMode::Norm2 => exp10 < -9 || exp10 >= 10,
    };

    let sign = if neg { "-" } else { "" };
    let body = if use_sci {
        render_sci(
            kept,
            exp10,
            opts.decimal_mark,
            matches!(opts.display_mode, DisplayMode::Sci(_)),
        )
    } else {
        render_normal(kept, exp10, opts.decimal_mark)
    };

    Some(format!("{sign}{body}"))
}

fn fits_fraction_display(r: &BigRational) -> bool {
    let n_digits = r.numer().abs().to_string().len();
    let d_digits = r.denom().to_string().len();
    n_digits <= MAX_FRACTION_DIGITS && d_digits <= MAX_FRACTION_DIGITS
}

fn rational_to_approx(r: &BigRational) -> f64 {
    let n = r.numer().to_f64().unwrap_or(f64::INFINITY);
    let d = r.denom().to_f64().unwrap_or(1.0);
    if d == 0.0 {
        f64::NAN
    } else {
        n / d
    }
}

pub fn format_f64(val: f64, opts: FormatOptions) -> String {
    if val.is_nan() {
        return "Math ERROR".to_string();
    }
    if val.is_infinite() {
        return "Math ERROR".to_string();
    }
    if val == 0.0 {
        return format_zero(opts);
    }

    let neg = val.is_sign_negative();
    let abs_val = val.abs();
    let sig_digits = match opts.display_mode {
        DisplayMode::Norm1 | DisplayMode::Norm2 => MAX_SIG_DIGITS,
        DisplayMode::Sci(n) => n.clamp(1, MAX_SIG_DIGITS),
    };

    let (digits, exp10) = round_sig_digits_half_to_even(abs_val, sig_digits);
    let use_sci = match opts.display_mode {
        DisplayMode::Sci(_) => true,
        DisplayMode::Norm1 => exp10 < -2 || exp10 >= 10,
        DisplayMode::Norm2 => exp10 < -9 || exp10 >= 10,
    };

    let sign = if neg { "-" } else { "" };
    let body = if use_sci {
        render_sci(&digits, exp10, opts.decimal_mark, matches!(opts.display_mode, DisplayMode::Sci(_)))
    } else {
        render_normal(&digits, exp10, opts.decimal_mark)
    };

    format!("{sign}{body}")
}

fn format_zero(opts: FormatOptions) -> String {
    match opts.display_mode {
        DisplayMode::Norm1 | DisplayMode::Norm2 => "0".to_string(),
        DisplayMode::Sci(n) => {
            let sig = n.clamp(1, MAX_SIG_DIGITS) as usize;
            if sig == 1 {
                "0e0".to_string()
            } else {
                let zeros = "0".repeat(sig - 1);
                format!("0{}0e0", opts.decimal_mark)
                    .replace("00e0", &format!("{zeros}e0"))
            }
        }
    }
}

fn round_sig_digits_half_to_even(abs_val: f64, sig_digits: u8) -> (Vec<u8>, i32) {
    // Format with generous precision first, then round half-to-even to `sig_digits`.
    let formatted = format!("{abs_val:.25e}");
    let mut parts = formatted.split('e');
    let mant_str = parts.next().unwrap_or("0");
    let exp_str = parts.next().unwrap_or("0");
    let mut exp10: i32 = exp_str.parse().unwrap_or(0);

    let mut raw_digits: Vec<u8> = mant_str
        .chars()
        .filter(|c| c.is_ascii_digit())
        .map(|c| (c as u8) - b'0')
        .collect();

    let n = sig_digits as usize;
    if raw_digits.len() <= n {
        raw_digits.resize(n + 1, 0);
    }

    let (kept, rest) = raw_digits.split_at_mut(n);
    let guard = rest[0];
    let has_rem = rest[1..].iter().any(|&d| d > 0);

    let round_up = guard > 5 || (guard == 5 && (has_rem || kept.last().copied().unwrap_or(0) % 2 == 1));
    if round_up {
        let mut carry = 1u8;
        for d in kept.iter_mut().rev() {
            let sum = *d + carry;
            if sum >= 10 {
                *d = sum - 10;
                carry = 1;
            } else {
                *d = sum;
                carry = 0;
                break;
            }
        }
        if carry > 0 {
            kept[0] = 1;
            for d in &mut kept[1..] {
                *d = 0;
            }
            exp10 += 1;
        }
    }

    (kept.to_vec(), exp10)
}

fn render_sci(digits: &[u8], exp10: i32, dec: char, fixed_width: bool) -> String {
    let mut s = String::new();
    s.push((b'0' + digits[0]) as char);

    let frac = if fixed_width {
        &digits[1..]
    } else {
        let mut end = digits.len();
        while end > 1 && digits[end - 1] == 0 {
            end -= 1;
        }
        &digits[1..end]
    };

    if !frac.is_empty() {
        s.push(dec);
        for &d in frac {
            s.push((b'0' + d) as char);
        }
    }

    s.push('e');
    s.push_str(&exp10.to_string());
    s
}

fn render_normal(digits: &[u8], exp10: i32, dec: char) -> String {
    let mut trimmed_len = digits.len();
    while trimmed_len > 1 && digits[trimmed_len - 1] == 0 {
        trimmed_len -= 1;
    }
    let d = &digits[..trimmed_len];

    if exp10 < 0 {
        let leading_zeros = (-exp10 - 1) as usize;
        let mut s = format!("0{dec}");
        for _ in 0..leading_zeros {
            s.push('0');
        }
        for &ch in d {
            s.push((b'0' + ch) as char);
        }
        s
    } else {
        let int_count = (exp10 as usize) + 1;
        let mut s = String::new();
        for i in 0..int_count {
            if i < d.len() {
                s.push((b'0' + d[i]) as char);
            } else {
                s.push('0');
            }
        }
        if int_count < d.len() {
            s.push(dec);
            for &ch in &d[int_count..] {
                s.push((b'0' + ch) as char);
            }
        }
        s
    }
}

pub fn big_rational_zero() -> BigRational {
    BigRational::from_integer(BigInt::zero())
}
