//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::LanguagePacks: language pack channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `languagePacks:*`:
//!   - `languagePacks:getAvailableLanguages()`: `[]` (no language pack catalog
//!     is configured in this host);
//!   - `languagePacks:getInstalledLanguages()`: `[]` (no language packs are
//!     installed);
//!   - `languagePacks:getBuiltInExtensionTranslationsUri(locale, extension)`:
//!     ack `LanguagePacks:GetBuiltInExtensionTranslationsURI` (null value; no
//!     built-in translation bundle ships with the host);
//!   - unknown `languagePacks:*` commands return `None`.
//! - `MUST` report empty lists/null acknowledgement rather than inventing
//!   locale data.
//!
//! ## Limits
//!
//! - Does not download, install or resolve language packs.
//! - Arguments are ignored.

/// Dispatches one `languagePacks:*` command, or `None` when unknown.
pub fn Route(
	Command:&str,

	_Arguments:&[Value],
) -> Option<Result<Value, String>> {

	match Command {
		"languagePacks:getAvailableLanguages"
		| "languagePacks:getInstalledLanguages" => Some(Ok(json!([]))),

		"languagePacks:getBuiltInExtensionTranslationsUri" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"LanguagePacks:GetBuiltInExtensionTranslationsUri",
				),
			))
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	#[test]
	fn LanguagePacks_Reports_No_Packs() {
		assert_eq!(
			Route("languagePacks:getAvailableLanguages", &[])
				.expect("available arm")
				.unwrap(),

			json!([])
		);

		assert_eq!(
			Route("languagePacks:getInstalledLanguages", &[])
				.expect("installed arm")
				.unwrap(),

			json!([])
		);

		assert_eq!(
			Route("languagePacks:getBuiltInExtensionTranslationsUri", &[])
				.expect("translations arm")
				.unwrap(),

			Value::Null
		);

		assert!(Route("languagePacks:unknown", &[]).is_none());
	}

	use super::*;
}

use serde_json::{Value, json};
