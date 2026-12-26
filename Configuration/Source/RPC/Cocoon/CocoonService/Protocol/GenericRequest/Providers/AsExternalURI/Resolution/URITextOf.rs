//! # Providers::AsExternalURI::Resolution::URITextOf: URI request text reader

/// Renders a URI-shaped request value (string, `{uri}`, or a `URIComponents`
/// object) as a full URL string, keeping the `file:` scheme.
pub(super) fn Fn(Value:&Value) -> String {

	match Value {
		Value::String(Text) => Text.clone(),

		Value::Array(Items) => {
			Items.first().map(|Item| self::Fn(Item)).unwrap_or_default()
		},

		Value::Object(Map) => {
			if let Some(Inner) = Map.get("uri") {
				let Text = self::Fn(Inner);

				if !Text.is_empty() {
					return Text;
				}
			}

			for Key in ["external", "value"] {
				if let Some(Text) = Map.get(Key).and_then(Value::as_str) {
					if !Text.is_empty() {
						return Text.to_string();
					}
				}
			}

			let Some(Scheme) = Map
				.get("scheme")
				.and_then(Value::as_str)
				.filter(|Each| !Each.is_empty())

			else {
				return String::new();
			};

			let Authority =
				Map.get("authority").and_then(Value::as_str).unwrap_or("");

			let Path = Map.get("path").and_then(Value::as_str).unwrap_or("");

			let Query = Map.get("query").and_then(Value::as_str).unwrap_or("");

			let Fragment =
				Map.get("fragment").and_then(Value::as_str).unwrap_or("");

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

			Text
		},

		_ => String::new(),
	}
}

use serde_json::Value;
