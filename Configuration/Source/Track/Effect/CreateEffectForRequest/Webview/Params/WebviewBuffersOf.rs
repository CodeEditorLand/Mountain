//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Webview::Params::WebviewBuffersOf: transfer buffers

/// Reads webview transfer buffers from a named `buffers`/`transfer`/
/// `arrayBuffers` field or from positional arguments after the handle and
/// message. Returns an empty array when no buffers are present.
pub fn Fn(Parameters:&Value) -> Value {
	if let Some(Buffers) = Parameters
		.get("buffers")
		.or_else(|| Parameters.get("transfer"))
		.or_else(|| Parameters.get("arrayBuffers"))
	{
		return Buffers.clone();
	}

	let Positional = match Parameters.get("args") {
		Some(Value::Array(Items)) => Some(Items),

		_ => Parameters.as_array(),
	};

	match Positional {
		Some(Items) => Value::Array(Items.iter().skip(2).cloned().collect()),

		None => Value::Array(Vec::new()),
	}
}

use serde_json::Value;
