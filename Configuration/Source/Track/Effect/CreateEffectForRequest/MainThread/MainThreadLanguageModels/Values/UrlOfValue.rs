//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Values::UrlOfValue: URI parser

/// Parses a URI string or component record into a `Url`.
pub(in super::super) fn Fn(Raw:&Value) -> Option<Url> {
	match Raw {
		Value::String(Text) => Url::parse(Text).ok(),

		Value::Object(Object) => {
			if let Some(Text) = Object.get("external").and_then(Value::as_str) {
				if let Ok(Parsed) = Url::parse(Text) {
					return Some(Parsed);
				}
			}

			let Scheme =
				Object.get("scheme").and_then(Value::as_str).unwrap_or("file");

			let Authority =
				Object.get("authority").and_then(Value::as_str).unwrap_or("");

			let Path = Object.get("path").and_then(Value::as_str).unwrap_or("");

			let mut Text = format!("{}://", Scheme);

			if !Authority.is_empty() {
				Text.push_str(Authority);
			}

			if !Path.starts_with('/') && !Path.is_empty() {
				Text.push('/');
			}

			Text.push_str(Path);

			if let Some(Query) = Object.get("query").and_then(Value::as_str) {
				if !Query.is_empty() {
					Text.push('?');

					Text.push_str(Query);
				}
			}

			if let Some(Fragment) =
				Object.get("fragment").and_then(Value::as_str)
			{
				if !Fragment.is_empty() {
					Text.push('#');

					Text.push_str(Fragment);
				}
			}

			Url::parse(&Text).ok()
		},

		_ => None,
	}
}

use serde_json::Value;
use url::Url;
