//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Terminal::Params::MatchResultParamOf: quick-fix match result reader
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Value`: reads a quick-fix match result from the
//!   `matchResult` field or positional index `1`.
//!
//! ## Limits
//!
//! - Returns `null` when neither the field nor the positional value exists.

/// Reads a quick-fix match result from the `matchResult` field or positional
/// index `1`.
pub(crate) fn Fn(Parameters: &Value) -> Value {
	Parameters
		.get("matchResult")
		.cloned()
		.unwrap_or_else(|| ValAt(Parameters, 1))
}

use serde_json::Value;

use crate::Track::Effect::CreateEffectForRequest::Utilities::Params::Value::ValAt::Fn as ValAt;
