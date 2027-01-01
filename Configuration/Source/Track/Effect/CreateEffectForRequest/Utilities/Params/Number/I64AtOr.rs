//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Number::I64AtOr: positional signed integer with default

/// Returns the signed integer at positional index `n`, or `default` when
/// missing or not a number.
pub fn Fn(p: &Value, n: usize, default: i64) -> i64 { M!(Int(p, n, default)) }

use serde_json::Value;
