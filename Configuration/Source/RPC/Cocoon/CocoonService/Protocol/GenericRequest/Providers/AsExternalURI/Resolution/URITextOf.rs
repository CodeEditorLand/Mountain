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
				if let Some(Text) = M!(Map |> Key(Key) |> Texted) {
					if !Text.is_empty() {
						return Text.to_string();
					}
				}
			}

			let Some(Scheme) = M!(Map |> Key("scheme") |> Texted)
				.filter(|Each| !Each.is_empty())
			else {
				return String::new();
			};

			let Authority = M!(Texted(Map, "authority", ""));

			let Path = M!(Texted(Map, "path", ""));

			let Query = M!(Texted(Map, "query", ""));

			let Fragment = M!(Texted(Map, "fragment", ""));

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
