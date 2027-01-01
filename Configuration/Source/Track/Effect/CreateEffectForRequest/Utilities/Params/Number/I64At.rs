//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Number::I64At: positional signed integer

/// Returns the signed integer at positional index `n`, or `0` when missing or
/// not a number.
pub fn Fn(p: &Value, n: usize) -> i64 { M!(Int(p, n, 0)) }

use serde_json::Value;
