//! # CreateEffectForRequest::LanguageFeatures::Support::Params::ArgOf: positional argument reader
//!
//! ## Contract
//!
//! - `Fn(&Value, usize) -> Value`: reads one positional argument with a `null`
//!   fallback.
//!
//! ## Limits
//!
//! - Returns `null` when `Index` is out of range.

/// Reads one positional argument with a `null` fallback.
pub fn Fn(Parameters: &Value, Index: usize) -> Value {
	Parameters.get(Index).cloned().unwrap_or(Value::Null)
}

use serde_json::Value;
