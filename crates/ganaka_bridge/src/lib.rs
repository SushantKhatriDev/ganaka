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
}
