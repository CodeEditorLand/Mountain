//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Languages::Parameters::StatusHandleOf: language-status handle reader
//!
//! ## Contract
//!
//! - `Fn(&Value) -> u32`: reads the numeric language-status handle from the
//!   first positional argument or the named `handle` field.
//!
//! ## Limits
//!
//! - Returns `0` when the handle is absent or not numeric.

/// Reads the numeric language-status handle from the first positional argument
/// or the named `handle` field.
pub(crate) fn Fn(Parameters:&Value) -> u32 {

	match Parameters {
		Value::Array(Items) => {
			Items.first().and_then(Value::as_u64).unwrap_or(0) as u32
		},

		Value::Object(Object) => {
			Object.get("handle").and_then(Value::as_u64).unwrap_or(0) as u32
		},

		_ => 0,
	}
}

use serde_json::Value;
