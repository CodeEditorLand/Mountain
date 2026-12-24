//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Secrets::Parameters::ExtractSecretKey: secret key extractor
//!
//! ## Contract
//!
//! - `Fn(&Value) -> (String, String)`: extracts `(Key, ExtensionIdentifier)`
//!   from an object (`key`, `extension_id` or `extensionId`) or from
//!   positional parameters (index 0 key, index 2 extension identifier).
//! - Missing fields fall back to `""` and `"unknown"` (mechanism: `Or("")`,
//!   `unwrap_or("unknown")`, `StringAtOr`).
//!
//! ## Limits
//!
//! - Does not validate the key or extension identifier.
//! - Does not distinguish a missing extension identifier from the literal
//!   `"unknown"`.

use serde_json::Value;

use crate::Track::Effect::CreateEffectForRequest::Utilities::Params::{
	Text::StringAt::Fn as StringAt, Text::StringAtOr::Fn as StringAtOr,
};

/// Extracts `(Key, ExtensionIdentifier)` from an object (`key`,
/// `extension_id` or `extensionId`) or from positional parameters (index 0
/// key, index 2 extension identifier).
///
/// Missing fields fall back to `""` and `"unknown"`.
pub(in super::super) fn Fn(Parameters:&Value) -> (String, String) {
	match Parameters.as_object() {
		Some(Object) => {
			let Key = M!(Object |> Key("key") |> Texted |> Or("") |> Genic);

			let ExtensionID = M!(Object |> Key("extension_id") |> Texted)
				.or_else(|| M!(Object |> Key("extensionId") |> Texted))
				.unwrap_or("unknown")
				.to_string();

			(Key, ExtensionID)
		},

		None => {
			let Key = StringAt(Parameters, 0);

			(Key, StringAtOr(Parameters, 2, "unknown"))
		},
	}
}
