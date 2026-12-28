//! # CreateEffectForRequest::FileWatcher::Path::WatchResourceURI: watch resource URI reader

/// Extracts a URI string from a watch resource (bare string or
/// `URIComponents`), reconstructing `scheme://authority/path` when the
/// ext-host object carries no `external` field.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Files::FileWatcher) fn Fn(
	Resource:&Value,
) -> String {

	match Resource {
		Value::String(Text) => Text.clone(),

		Value::Object(Object) => {
			if let Some(Text) = Object
				.get("external")
				.or_else(|| Object.get("value"))
				.and_then(Value::as_str)

			{
				if !Text.is_empty() {
					return Text.to_string();
				}
			}

			let Scheme =
				Object.get("scheme").and_then(Value::as_str).unwrap_or("");

			let Path = Object.get("path").and_then(Value::as_str).unwrap_or("");

			if !Scheme.is_empty() {
				return format!(
					"{}://{}{}",

					Scheme,

					Object
						.get("authority")
						.and_then(Value::as_str)
						.unwrap_or(""),

					Path
				);
			}

			Path.to_string()
		},

		_ => String::new(),
	}
}

use serde_json::Value;
