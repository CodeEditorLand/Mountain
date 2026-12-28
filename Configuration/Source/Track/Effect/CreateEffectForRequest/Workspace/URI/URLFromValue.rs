//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Workspace::URI::URLFromValue: URI value parser

/// Reads a URI-shaped value (bare string or `URIComponents` object) into a
/// parseable URL.
pub(in super::super) fn Fn(Value:&Value) -> Option<url::Url> {

	match Value {
		Value::String(Text) => url::Url::parse(Text).ok(),

		Value::Object(Object) => {
			if let Some(External) =
				Object.get("external").and_then(Value::as_str)

			{
				return url::Url::parse(External).ok();
			}

			if let Some(Inner) = Object.get("value").and_then(Value::as_str) {
				return url::Url::parse(Inner).ok();
			}

			let Authority =
				Object.get("authority").and_then(Value::as_str).unwrap_or("");

			let Path = Object.get("path").and_then(Value::as_str).unwrap_or("");

			url::Url::parse(&format!(
				"{}://{}{}",

				Object.get("scheme").and_then(Value::as_str).unwrap_or("file"),

				Authority,

				Path
			))
			.ok()
		},

		_ => None,
	}
}

use serde_json::Value;
