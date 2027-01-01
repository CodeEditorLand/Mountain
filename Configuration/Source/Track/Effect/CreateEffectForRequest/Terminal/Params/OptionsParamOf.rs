//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Terminal::Params::OptionsParamOf: options payload reader
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Value`: reads an options object from the `options` field or
//!   positional index `1`.
//!
//! ## Limits
//!
//! - Returns `null` when neither the field nor the positional value exists.

/// Reads an options object from the `options` field or positional index `1`.
pub(crate) fn Fn(Parameters: &Value) -> Value {
	Parameters.get("options").cloned().unwrap_or_else(|| ValAt(Parameters, 1))
}

use serde_json::Value;

use crate::Track::Effect::CreateEffectForRequest::Utilities::Params::Value::ValAt::Fn as ValAt;
