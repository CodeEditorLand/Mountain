//! # LibraryMountain::Track::Effect::CreateEffectForRequest::WindowUI::OpenURI::OpenURIText: URI-shaped value renderer
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Option<String>`: renders a URI-shaped value (string, URI
//!   components object or `{ uri }` wrapper) as a URI string.

/// Renders a URI-shaped value (string, URI components object or `{ uri }`
/// wrapper) as a URI string.
pub fn Fn(Value_:&Value) -> Option<String> {

	match Value_ {
		Value::String(Text) if !Text.is_empty() => Some(Text.clone()),

		Value::Object(Object) => {
			for Key in ["external", "value", "href", "_formatted"] {
				if let Some(Text) = Object.get(Key).and_then(Value::as_str) {
					if !Text.is_empty() {
						return Some(Text.to_string());
					}
				}
			}

			if let Some(Inner) = Object.get("uri") {
				if let Some(Text) = Fn(Inner) {
					return Some(Text);
				}
			}

			let Scheme = Object
				.get("scheme")
				.or_else(|| Object.get("_scheme"))
				.and_then(Value::as_str)?;

			if Scheme.is_empty() {
				return None;
			}

			let Authority = Object
				.get("authority")
				.or_else(|| Object.get("_authority"))
				.and_then(Value::as_str)
				.unwrap_or("");

			let Path = Object
				.get("path")
				.or_else(|| Object.get("_path"))
				.and_then(Value::as_str)
				.unwrap_or("");

			let Query = Object
				.get("query")
				.or_else(|| Object.get("_query"))
				.and_then(Value::as_str)
				.unwrap_or("");

			let Fragment = Object
				.get("fragment")
				.or_else(|| Object.get("_fragment"))
				.and_then(Value::as_str)
				.unwrap_or("");

			let mut Text = format!("{}:", Scheme);

			if !Authority.is_empty() {
				Text.push_str("//");

				Text.push_str(Authority);
			}

			if !Path.is_empty() {
				if !Authority.is_empty() && !Path.starts_with('/') {
					Text.push('/');
				}

				Text.push_str(Path);
			}

			if !Query.is_empty() {
				Text.push('?');

				Text.push_str(Query);
			}

			if !Fragment.is_empty() {
				Text.push('#');

				Text.push_str(Fragment);
			}

			Some(Text)
		},

		_ => None,
	}
}

use serde_json::Value;
