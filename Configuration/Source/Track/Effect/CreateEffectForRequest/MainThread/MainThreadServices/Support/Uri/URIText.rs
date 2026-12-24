//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::Uri::URIText: URI text reader

/// Reads a URI-shaped value (bare string or `UriComponents` object) into its
/// canonical string form (`scheme://authority/path?query#fragment`).
pub(crate) fn Fn(Value:&Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Object(Object) => {
			if let Some(External) =
				Object.get("external").and_then(Value::as_str)
			{
				return External.to_string();
			}

			if let Some(Scheme) = Object.get("scheme").and_then(Value::as_str) {
				let Authority = Object
					.get("authority")
					.and_then(Value::as_str)
					.unwrap_or("");

				let Path =
					Object.get("path").and_then(Value::as_str).unwrap_or("");

				let Query =
					Object.get("query").and_then(Value::as_str).unwrap_or("");

				let Fragment = Object
					.get("fragment")
					.and_then(Value::as_str)
					.unwrap_or("");

				let mut Text = format!("{}://{}{}", Scheme, Authority, Path);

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

			Object
				.get("value")
				.or_else(|| Object.get("path"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}

use serde_json::Value;
