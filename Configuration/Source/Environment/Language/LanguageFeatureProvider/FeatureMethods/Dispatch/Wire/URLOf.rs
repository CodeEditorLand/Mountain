//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Wire::URLOf: fn

/// Reads a URI string or `URIComponents` object into a URL.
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

				let Query =
					Object.get("query").and_then(Value::as_str).unwrap_or("");

				let Fragment = Object
					.get("fragment")
					.and_then(Value::as_str)
					.unwrap_or("");

				let mut Text = format!(
					"{}://{}{}",

					Object
						.get("scheme")
						.and_then(Value::as_str)
						.unwrap_or("file"),

					Authority,

					Path
				);

				if !Query.is_empty() {
					Text.push('?');

					Text.push_str(Query);
				}

				if !Fragment.is_empty() {
					Text.push('#');

					Text.push_str(Fragment);
				}

				Text
			}
		},

		_ => return None,
	};

	match Text.is_empty() {
		true => None,

		false => Url::parse(&Text).ok(),
	}
}

use Common::LanguageFeature::DTO::{
	Location as LocationDTO,
	Position as PositionDTO,
	Range as RangeDTO,
	TextEdit as TextEditDTO,
};

use serde_json::{Map, Value, json};

use url::Url;
