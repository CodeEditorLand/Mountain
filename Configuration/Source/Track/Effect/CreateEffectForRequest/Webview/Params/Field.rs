//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Webview::Params::Field: named or positional field

/// Returns a clone of the named field when `Parameters` is an object, or the
/// positional value at `Index` otherwise (`Null` when neither is present).
pub fn Fn(Parameters: &Value, Name: &str, Index: usize) -> Value {
	match Parameters.get(Name) {
		Some(Value) => Value.clone(),

		None => Parameters.get(Index).cloned().unwrap_or(Value::Null),
	}
}

use serde_json::Value;
