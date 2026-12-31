//! # LibraryMountain::ExtensionManagement::Gallery::Options::Query_Options::From_Object: From_Object

impl OptionsQuery_Options {
	/// Reads `productVersion`, `preRelease`/`includePreRelease` and
	/// `compatible` from one options object (or an extension envelope's
	/// `properties`).
	pub fn From_Object(Object:&Map<String, Value>, Defaults:&Self) -> Self {
		let mut Out = Defaults.clone();

		let Properties = Object.get("properties").and_then(Value::as_object);

		if let Some(Product) = Object.get("productVersion").or_else(|| {
			Properties.and_then(|Properties| Properties.get("productVersion"))
		}) {
			let Version = match Product {
				Value::String(Text) => Text.trim().to_string(),

				Value::Object(Fields) => {
					Fields
						.get("version")
						.and_then(Value::as_str)
						.unwrap_or("")
						.trim()
						.to_string()
				},

				_ => String::new(),
			};

			if !Version.is_empty() {
				Out.ProductVersion = Version;
			}

			if let Value::Object(Fields) = Product {
				if let Some(Date) = Fields.get("date").and_then(Value::as_str) {
					let Date = Date.trim();

					if !Date.is_empty() {
						Out.ProductDate = Some(Date.to_string());
					}
				}
			}
		}

		if let Some(Compatible) =
			Object.get("compatible").and_then(Value::as_bool).or_else(|| {
				Properties
					.and_then(|Properties| Properties.get("compatible"))
					.and_then(Value::as_bool)
			}) {
			Out.Compatible = Compatible;
		}

		if let Some(PreRelease) = Object
			.get("preRelease")
			.and_then(Value::as_bool)
			.or_else(|| {
				Object.get("isPreReleaseVersion").and_then(Value::as_bool)
			})
			.or_else(|| {
				Object.get("includePreRelease").and_then(Value::as_bool)
			})
			.or_else(|| {
				Properties
					.and_then(|Properties| Properties.get("preRelease"))
					.and_then(Value::as_bool)
			})
			.or_else(|| {
				Properties
					.and_then(|Properties| {
						Properties.get("isPreReleaseVersion")
					})
					.and_then(Value::as_bool)
			})
			.or_else(|| {
				Properties
					.and_then(|Properties| Properties.get("includePreRelease"))
					.and_then(Value::as_bool)
			}) {
			Out.IncludePreRelease = PreRelease;
		}

		Out
	}
}

use serde_json::{Map, Value};

use super::OptionsQuery_Options;
