//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Webview::Params::TextAt: named or positional text

/// Returns the string at a named field or positional index, or `""`.
pub fn Fn(Parameters: &Value, Name: &str, Index: usize) -> String {
	match super::Field::Fn(Parameters, Name, Index) {
		Value::String(Text) => Text,

		_ => String::new(),
	}
}

use serde_json::Value;
