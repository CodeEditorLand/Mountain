//! # CreateEffectForRequest::SCM::URI::RootURIString: SCM root URI string builder

/// Rebuilds a URL string from a VS Code URI payload JSON object, a bare
/// string, or an `{ external }` / `{ path }` object. Falls back to `file:///`.
pub(in super::super) fn Fn(Raw:&Value) -> String {

	match Raw {
		Value::String(Text) if !Text.is_empty() => Text.clone(),

		Value::Object(Object) => {
			if let Some(Text) = Object.get("external").and_then(Value::as_str) {
				return Text.to_string();
			}

			if let Some(Text) = Object.get("path").and_then(Value::as_str) {
				if Text.starts_with('/') {
					return format!("file://{}", Text);
				}
			}

			let Scheme =
				Object.get("scheme").and_then(Value::as_str).unwrap_or("");

			if !Scheme.is_empty() {
				let Path =
					Object.get("path").and_then(Value::as_str).unwrap_or("");

				let Query =
					Object.get("query").and_then(Value::as_str).unwrap_or("");

				let Fragment = Object
					.get("fragment")
					.and_then(Value::as_str)
					.unwrap_or("");

				let mut URL = format!(
					"{}://{}{}",

					Scheme,

					Object
						.get("authority")
						.and_then(Value::as_str)
						.unwrap_or(""),

					Path
				);

				if !Query.is_empty() {
					URL.push('?');

					URL.push_str(Query);
				}

				if !Fragment.is_empty() {
					URL.push('#');

					URL.push_str(Fragment);
				}

				return URL;
			}

			"file:///".to_string()
		},

		_ => "file:///".to_string(),
	}
}

use serde_json::Value;
