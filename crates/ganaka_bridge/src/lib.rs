use ganaka_core::error::CalcError;
use ganaka_core::eval::EvalContext;
use ganaka_core::evaluate_and_format;
use ganaka_core::format::{DisplayMode, FormatOptions};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BridgeDisplayMode {
    Norm1,
    Norm2,
    Sci(u8),
}

impl From<BridgeDisplayMode> for DisplayMode {
    fn from(mode: BridgeDisplayMode) -> Self {
        match mode {
            BridgeDisplayMode::Norm1 => DisplayMode::Norm1,
            BridgeDisplayMode::Norm2 => DisplayMode::Norm2,
            BridgeDisplayMode::Sci(n) => DisplayMode::Sci(n),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BridgeUserPrefs {
    pub display_mode: BridgeDisplayMode,
    pub use_comma: bool,
    pub allow_fractions: bool,
    pub history_enabled: bool,
}

impl Default for BridgeUserPrefs {
    fn default() -> Self {
        Self {
            display_mode: BridgeDisplayMode::Norm1,
            use_comma: false,
            allow_fractions: false,
            history_enabled: false,
        }
    }
}

pub fn eval_formatted(
    expression: &str,
    mode: BridgeDisplayMode,
    use_comma: bool,
    allow_fractions: bool,
) -> Result<String, CalcError> {
    let ctx = EvalContext::default();
    let opts = FormatOptions {
        display_mode: mode.into(),
        decimal_mark: if use_comma { ',' } else { '.' },
        allow_fractions,
    };
    evaluate_and_format(expression, &ctx, opts)
}

pub fn eval_with_prefs(expression: &str, prefs: BridgeUserPrefs) -> Result<String, CalcError> {
    eval_formatted(
        expression,
        prefs.display_mode,
        prefs.use_comma,
        prefs.allow_fractions,
    )
}
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_uint};
use std::panic;

/// Maximum input expression size in bytes to bound CPU time (battery) and heap growth (RAM).
pub const MAX_EXPR_BYTES: usize = 4096;

/// Display mode tag for C ABI:
/// `0` = Norm1, `1` = Norm2, `2` = Sci(`sci_digits`).
///
/// Evaluates a C string expression under `ganaka_core` and writes a NUL-terminated
/// result or error string into `out_result` or `out_error`.
///
/// # Safety
/// - `expr_ptr`, when non-null, must point to a valid NUL-terminated C string within `MAX_EXPR_BYTES`.
/// - `out_result` and `out_error`, when non-null, must point to writable `*mut c_char` slots.
/// - Any non-null pointer written to `out_result` or `out_error` must later be freed with `ganaka_free_string`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ganaka_eval_c(
    expr_ptr: *const c_char,
    mode_tag: c_uint,
    sci_digits: c_uint,
    use_comma: c_int,
    allow_fractions: c_int,
    out_result: *mut *mut c_char,
    out_error: *mut *mut c_char,
) -> c_int {
    let res = panic::catch_unwind(|| -> Result<String, String> {
        if expr_ptr.is_null() || out_result.is_null() || out_error.is_null() {
            return Err("Null pointer passed to ganaka_eval_c".to_string());
        }

        let c_expr = unsafe { CStr::from_ptr(expr_ptr) };
        let bytes = c_expr.to_bytes();
        if bytes.len() > MAX_EXPR_BYTES {
            return Err(format!(
                "Expression exceeds maximum allowed length of {MAX_EXPR_BYTES} bytes"
            ));
        }

        let expr =
            std::str::from_utf8(bytes).map_err(|e| format!("Invalid UTF-8 expression: {e}"))?;

        let mode = match mode_tag {
            0 => BridgeDisplayMode::Norm1,
            1 => BridgeDisplayMode::Norm2,
            2 => {
                let digits = u8::try_from(sci_digits)
                    .map_err(|_| "Scientific notation digits out of range".to_string())?;
                BridgeDisplayMode::Sci(digits)
            }
            _ => return Err(format!("Unknown display mode tag: {mode_tag}")),
        };

        let prefs = BridgeUserPrefs {
            display_mode: mode,
            use_comma: use_comma != 0,
            allow_fractions: allow_fractions != 0,
            history_enabled: false,
        };

        eval_with_prefs(expr, prefs).map_err(|err| format!("{err:?}"))
    });

    unsafe {
        if !out_result.is_null() {
            *out_result = std::ptr::null_mut();
        }
        if !out_error.is_null() {
            *out_error = std::ptr::null_mut();
        }
    }

    match res {
        Ok(Ok(formatted)) => {
            if let Ok(c_str) = CString::new(formatted) {
                unsafe { *out_result = c_str.into_raw() };
                0
            } else {
                unsafe { write_c_err(out_error, "Result contained interior NUL byte") };
                1
            }
        }
        Ok(Err(msg)) => {
            unsafe { write_c_err(out_error, &msg) };
            1
        }
        Err(_) => {
            unsafe { write_c_err(out_error, "Panic caught in ganaka_eval_c") };
            2
        }
    }
}

unsafe fn write_c_err(out_error: *mut *mut c_char, msg: &str) {
    if out_error.is_null() {
        return;
    }
    let sanitized = msg.replace('\0', " ");
    if let Ok(c_str) = CString::new(sanitized) {
        unsafe {
            *out_error = c_str.into_raw();
        }
    }
}

/// Frees a string allocated by `ganaka_eval_c`.
///
/// # Safety
/// - `ptr` must be either null or a pointer previously returned by `ganaka_eval_c` and not yet freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ganaka_free_string(ptr: *mut c_char) {
    if ptr.is_null() {
        return;
    }
    unsafe {
        let _ = CString::from_raw(ptr);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_prefs_keep_history_disabled() {
        let prefs = BridgeUserPrefs::default();
        assert!(!prefs.history_enabled);
        assert_eq!(prefs.display_mode, BridgeDisplayMode::Norm1);
        assert!(!prefs.use_comma);
        assert!(!prefs.allow_fractions);
    }

    #[test]
    fn evaluates_across_display_modes_and_marks() {
        assert_eq!(
            eval_formatted("1 / 4", BridgeDisplayMode::Norm1, false, false).unwrap(),
            "0.25"
        );
        assert_eq!(
            eval_formatted("1 / 4", BridgeDisplayMode::Norm1, true, false).unwrap(),
            "0,25"
        );
        assert_eq!(
            eval_formatted("2 / 3", BridgeDisplayMode::Norm1, false, true).unwrap(),
            "2/3"
        );
        assert_eq!(
            eval_formatted("1 / 1000", BridgeDisplayMode::Norm1, false, false).unwrap(),
            "1e-3"
        );
        assert_eq!(
            eval_formatted("1 / 1000", BridgeDisplayMode::Norm2, false, false).unwrap(),
            "0.001"
        );
        assert_eq!(
            eval_formatted("1235 / 1000", BridgeDisplayMode::Sci(3), false, false).unwrap(),
            "1.24e0"
        );
    }

    #[test]
    fn propagates_eval_errors() {
        assert!(eval_formatted("1 / 0", BridgeDisplayMode::Norm1, false, false).is_err());
    }

    #[test]
    fn ffi_eval_success_and_error_paths() {
        let expr = CString::new("1 / 4").unwrap();
        let mut out_res: *mut c_char = std::ptr::null_mut();
        let mut out_err: *mut c_char = std::ptr::null_mut();

        let code = unsafe { ganaka_eval_c(expr.as_ptr(), 0, 0, 1, 0, &mut out_res, &mut out_err) };
        assert_eq!(code, 0);
        assert!(out_err.is_null());
        assert!(!out_res.is_null());
        let text = unsafe { CStr::from_ptr(out_res) }.to_str().unwrap();
        assert_eq!(text, "0,25");
        unsafe { ganaka_free_string(out_res) };

        let bad_expr = CString::new("1 / 0").unwrap();
        let mut err_res: *mut c_char = std::ptr::null_mut();
        let mut err_msg: *mut c_char = std::ptr::null_mut();
        let err_code =
            unsafe { ganaka_eval_c(bad_expr.as_ptr(), 0, 0, 0, 0, &mut err_res, &mut err_msg) };
        assert_eq!(err_code, 1);
        assert!(err_res.is_null());
        assert!(!err_msg.is_null());
        unsafe { ganaka_free_string(err_msg) };
    }

    #[test]
    fn ffi_rejects_null_and_oversized_input() {
        let mut out_res: *mut c_char = std::ptr::null_mut();
        let mut out_err: *mut c_char = std::ptr::null_mut();
        let code =
            unsafe { ganaka_eval_c(std::ptr::null(), 0, 0, 0, 0, &mut out_res, &mut out_err) };
        assert_eq!(code, 1);
        assert!(!out_err.is_null());
        unsafe { ganaka_free_string(out_err) };

        let big = CString::new("1".repeat(MAX_EXPR_BYTES + 1)).unwrap();
        let mut big_res: *mut c_char = std::ptr::null_mut();
        let mut big_err: *mut c_char = std::ptr::null_mut();
        let big_code =
            unsafe { ganaka_eval_c(big.as_ptr(), 0, 0, 0, 0, &mut big_res, &mut big_err) };
        assert_eq!(big_code, 1);
        assert!(!big_err.is_null());
        unsafe { ganaka_free_string(big_err) };
    }
}
