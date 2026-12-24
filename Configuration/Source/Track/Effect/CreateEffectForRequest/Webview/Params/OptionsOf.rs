//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Webview::Params::OptionsOf: registration options

/// Reads the options for a webview registration from a named `options` field
/// or positional index `Index` (unwrapping a named `args` array when present).
pub fn Fn(Parameters:&Value, Index:usize) -> Value {
	if let Some(Options) = Parameters.get("options") {
		return Options.clone();
	}

	let Positional = match Parameters.get("args") {
		Some(Value::Array(Items)) => Some(Items),

		_ => Parameters.as_array(),
	};

	Positional
		.and_then(|Items| Items.get(Index).cloned())
		.unwrap_or(Value::Null)
}

use serde_json::Value;
