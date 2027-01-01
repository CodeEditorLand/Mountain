//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Webview::Params::At: positional value

/// Returns a clone of the positional value at `Index`, or `Null`.
pub fn Fn(Parameters: &Value, Index: usize) -> Value {
	Parameters.get(Index).cloned().unwrap_or(Value::Null)
}

use serde_json::Value;
