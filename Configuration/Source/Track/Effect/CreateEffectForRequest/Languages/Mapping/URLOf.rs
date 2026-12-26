//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Languages::Mapping::URLOf: URI value parser
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Option<URL>`: reads a URI-shaped value (bare string or
//!   `URIComponents` object) into a parseable URL.
//!
//! ## Limits
//!
//! - Returns `None` for empty or unparseable values and non-string/object
//!   shapes.

/// Reads a URI-shaped value (bare string or `URIComponents` object) into a
/// parseable URL.
pub(crate) fn Fn(Value:&Value) -> Option<Url> {

	let Text = match Value {
		Value::String(Text) => Text.clone(),

		Value::Object(Object) => {
			if let Some(External) =
				Object.get("external").and_then(Value::as_str)

			{
				External.to_string()
			} else if let Some(Value_) =
				Object.get("value").and_then(Value::as_str)

			{
				Value_.to_string()
			} else {
				let Authority = Object
					.get("authority")
					.and_then(Value::as_str)
					.unwrap_or("");

				let Path =
					Object.get("path").and_then(Value::as_str).unwrap_or("");

				format!(
					"{}://{}{}",

					Object
						.get("scheme")
						.and_then(Value::as_str)
						.unwrap_or("file"),

					Authority,

					Path
				)
			}
		},

		_ => return None,
	};

	match Text.is_empty() {
		true => None,

		false => Url::parse(&Text).ok(),
	}
}

use serde_json::Value;

use url::Url;
