//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Values::URLOfValue: URI parser

/// Parses a URI string or component record into a `URL`.
pub(in super::super) fn Fn(Raw:&Value) -> Option<Url> {

	match Raw {
		Value::String(Text) => Url::parse(Text).ok(),

		Value::Object(Object) => {
			if let Some(Text) = Object.get("external").and_then(Value::as_str) {
				if let Ok(Parsed) = Url::parse(Text) {
					return Some(Parsed);
				}
			}

			let Authority =
				Object.get("authority").and_then(Value::as_str).unwrap_or("");

			let Path = Object.get("path").and_then(Value::as_str).unwrap_or("");

			let Scheme =
				Object.get("scheme").and_then(Value::as_str).unwrap_or("file");

			let Query =
				Object.get("query").and_then(Value::as_str).unwrap_or("");

			let Fragment =
				Object.get("fragment").and_then(Value::as_str).unwrap_or("");

			let Joined = if !Path.starts_with('/') && !Path.is_empty() {
				format!("/{Path}")
			} else {
				Path.to_string()
			};

			let Text = Hosted::URL::Build::Fn(
				Scheme, Authority, &Joined, Query, Fragment,
			);

			Url::parse(&Text).ok()
		},

		_ => None,
	}
}

use serde_json::Value;

use url::Url;
