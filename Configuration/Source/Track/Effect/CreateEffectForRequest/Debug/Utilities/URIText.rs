//! # CreateEffectForRequest::Debug::Utilities::URIText: URI-shaped value reader

/// Reads a URI-shaped value (bare string or `URIComponents` object) into its
/// string form. Component objects without `external`/`value` are reassembled
/// as `scheme://authority/path?query#fragment` (mirroring `URI.toString()`,
/// including the `file://` form when the authority is empty) so Sky can parse
/// the URI and match breakpoints by URI.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Runtime::Debug) fn Fn(
	Value:&Value,
) -> String {

	match Value {
		Value::String(Text) => Text.clone(),

		Value::Object(Object) => {
			if let Some(Text) = Object
				.get("external")
				.or_else(|| Object.get("value"))
				.and_then(Value::as_str)

			{
				return Text.to_string();
			}

			if let (Some(Scheme), Some(Path)) = (
				Object.get("scheme").and_then(Value::as_str),

				Object.get("path").and_then(Value::as_str),
			) {
				let Authority = Object
					.get("authority")
					.and_then(Value::as_str)
					.unwrap_or("");

				let Query =
					Object.get("query").and_then(Value::as_str).unwrap_or("");

				let Fragment = Object
					.get("fragment")
					.and_then(Value::as_str)
					.unwrap_or("");

				let mut Text = format!("{}:", Scheme);

				if !Authority.is_empty() || Scheme == "file" {
					Text.push_str("//");
				}

				Text.push_str(Authority);

				Text.push_str(Path);

				if !Query.is_empty() {
					Text.push('?');

					Text.push_str(Query);
				}

				if !Fragment.is_empty() {
					Text.push('#');

					Text.push_str(Fragment);
				}

				return Text;
			}

			Object.get("path").and_then(Value::as_str).unwrap_or("").to_string()
		},

		_ => String::new(),
	}
}

use serde_json::Value;
