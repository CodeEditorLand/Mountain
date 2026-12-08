//! Normalise an `extensionLocation` (or any similar) field that arrives
//! as either a URL string, a pre-built `URIComponents` object (possibly
//! already tagged), or is missing / null. The output is always a
//! tagged object with the five URI fields.

use serde_json::Value;

use crate::IPC::URIComponents::{FromFilePath, FromURL, StampMidURI};

pub fn Fn(Raw:Option<&Value>) -> Value {
	match Raw {
		Some(Value::Object(Map)) if Map.contains_key("scheme") => {
			StampMidURI::Fn(Value::Object(Map.clone()))
		},

		Some(Value::String(Url)) => FromURL::Fn(Url),

		// {"value": "url_string"} - legacy cache loader format where the URI
		// was mistakenly wrapped in the Identifier shape. Unwrap and parse as
		// URL.
		Some(Value::Object(Map)) if Map.contains_key("value") => {
			match Map.get("value") {
	Some(Value::String(Url)) => {
					FromURL::Fn(Url)
			
	},

	_ => {
					FromFilePath::Fn("/extensions/unknown")
			
	}}
		},

		_ => FromFilePath::Fn("/extensions/unknown"),
	}
}
