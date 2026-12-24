//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Webview::Params::WebviewViewIDOf: webview view id

use serde_json::Value;

/// Reads the view id for a webview view provider from a named
/// `viewId`/`viewType` field, a positional `[extensionData, viewType, ...]` or
/// `[handle, viewId]` array, or a named `args` array. When
/// `RequireNonEmptySecond` is true (unregistration) an empty second element
/// falls through to the first; registration keeps an explicit empty second so
/// the provider's empty-id validation reports it.
pub fn Fn(Parameters:&Value, RequireNonEmptySecond:bool) -> String {
	if let Some(ViewID) = Parameters
		.get("viewId")
		.or_else(|| Parameters.get("viewType"))
		.and_then(Value::as_str)
	{
		if !ViewID.is_empty() {
			return ViewID.to_string();
		}
	}

	let Positional = match Parameters.get("args") {
		Some(Value::Array(Items)) => Some(Items),

		_ => Parameters.as_array(),
	};

	if let Some(Items) = Positional {
		if let Some(Text) = Items.get(1).and_then(Value::as_str) {
			if !RequireNonEmptySecond || !Text.is_empty() {
				return Text.to_string();
			}
		}

		if let Some(Text) = Items.first().and_then(Value::as_str) {
			return Text.to_string();
		}
	}

	String::new()
}
