//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Parameters::Resource::Uri_Value: URI value conversion

use serde_json::Value;

/// Converts a raw value to URI text.
pub(in super::super) fn Fn(Raw:Option<&Value>) -> String {
	match Raw {
		Some(Value::String(Text)) => Text.clone(),

		Some(Value::Object(Map)) => {
			if let Some(Uri) = Map.get("uri") {
				let Nested = Fn(Some(Uri));

				if !Nested.is_empty() {
					return Nested;
				}
			}

			if let Some(Text) = Map.get("value").and_then(Value::as_str) {
				return Text.to_string();
			}

			if let Some(Scheme) = Map.get("scheme").and_then(Value::as_str) {
				let Path =
					Map.get("path").and_then(Value::as_str).unwrap_or("");

				if Scheme == "file" {
					return Path.to_string();
				}

				let Authority =
					Map.get("authority").and_then(Value::as_str).unwrap_or("");

				if Authority.is_empty() {
					return format!("{}:{}", Scheme, Path);
				}

				return format!("{}://{}{}", Scheme, Authority, Path);
			}

			String::new()
		},

		_ => String::new(),
	}
}
