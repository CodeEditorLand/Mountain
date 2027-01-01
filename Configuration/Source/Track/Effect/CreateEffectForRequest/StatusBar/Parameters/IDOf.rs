//! # LibraryMountain::Track::Effect::CreateEffectForRequest::StatusBar::Parameters::IDOf: status-bar identifier reader
//!
//! ## Contract
//!
//! - `Fn(&Value, &[&str]) -> String`: reads an entry or message id from the
//!   named field aliases on an object, or the first positional string, or a
//!   bare string; returns `""` when absent.
//!
//! ## Limits
//!
//! - Never fails; a missing or mistyped id becomes `""`.

/// Reads an entry or message id from the named field aliases on an object, or
/// the first positional string, or a bare string. Returns `""` when absent.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Interface::StatusBar) fn Fn(
	Parameters: &Value,

	Names: &[&str],
) -> String {
	match Parameters {
		Value::Array(Items) => {
			Items.first().and_then(Value::as_str).unwrap_or("").to_string()
		},

		Value::Object(Object) => {
			Names
				.iter()
				.find_map(|Name| Object.get(*Name).and_then(Value::as_str))
				.unwrap_or("")
				.to_string()
		},

		Value::String(Text) => Text.clone(),

		_ => String::new(),
	}
}

use serde_json::Value;
