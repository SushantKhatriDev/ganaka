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
