//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Terminal::Provider::ExtensionIDOf: contributing extension id reader
//!
//! ## Contract
//!
//! - `Fn(&Value) -> String`: reads the contributing extension id from a named
//!   `extensionId` field or positional index `1`.
//!
//! ## Limits
//!
//! - Returns `""` when neither the field nor the positional value is text.

/// Reads the contributing extension id from a named `extensionId` field or
/// positional index `1`.
pub(crate) fn Fn(Parameters:&Value) -> String {

	Parameters
		.get("extensionId")
		.or_else(|| Parameters.get("extension_id"))
		.and_then(Value::as_str)
		.map(str::to_string)
		.unwrap_or_else(|| StringAt(Parameters, 1))
}

use serde_json::Value;

use crate::Track::Effect::CreateEffectForRequest::Utilities::Params::Text::StringAt::Fn as StringAt;
