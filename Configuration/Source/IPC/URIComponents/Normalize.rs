//! # Mountain::IPC::URIComponents::Normalize
//!
//! ## What this is
//!
//! Normalises an `extensionLocation`-style field arriving as a URL string, a
//! pre-built `URIComponents` object (possibly already tagged), a legacy
//! `{ "value": "url" }` wrapper, or missing/null, into a tagged object with
//! the five URI fields.
//!
//! ## What it refuses
//!
//! - Unrecognised shapes: fall back to `file:///extensions/unknown`.

use serde_json::Value;

use crate::IPC::URIComponents::{FromFilePath, FromURL, StampMidURI};

pub fn Fn(Raw:Option<&Value>) -> Value {
	match Raw {
		Some(Value::Object(Map)) if Map.contains_key("scheme") => {
			StampMidURI::Fn(Value::Object(Map.clone()))
		},

		Some(Value::String(URL)) => FromURL::Fn(URL),

		// {"value": "url_string"} - legacy cache loader format where the URI
		// was mistakenly wrapped in the Identifier shape. Unwrap and parse as
		// URL.
		Some(Value::Object(Map)) if Map.contains_key("value") => {
			match M!(Map |> Key("value")) {
				Some(Value::String(URL)) => FromURL::Fn(URL),

				_ => FromFilePath::Fn("/extensions/unknown"),
			}
		},

		_ => FromFilePath::Fn("/extensions/unknown"),
	}
}
