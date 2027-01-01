//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::LanguageDetection: language detection channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `languageDetection:*`:
//!   - `languageDetection:detectLanguage(content)`: ack
//!     `LanguageDetection:DetectLanguage` (null value; no detection model is
//!     configured in this host);
//!   - `languageDetection:provideLanguageDetectionHints()`: `{ fileExtensions:
//!     { extensions: [] } }` (no language hints);
//!   - unknown `languageDetection:*` commands return `None`.
//! - `MUST` return the null acknowledgement/empty hints rather than guessing a
//!   language.
//!
//! ## Limits
//!
//! - Does not run any language-detection model or extension mapping.
//! - Arguments are ignored.

/// Dispatches one `languageDetection:*` command, or `None` when unknown.
pub fn Route(
	Command:&str,

	_Arguments:&[Value],
) -> Option<Result<Value, String>> {

	match Command {
		"languageDetection:detectLanguage" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"LanguageDetection:DetectLanguage",
				),
			))
		},

		"languageDetection:provideLanguageDetectionHints" => {
			Some(Ok(json!({ "fileExtensions": { "extensions": [] } })))
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	#[test]
	fn LanguageDetection_Reports_No_Model() {
		assert_eq!(
			Route("languageDetection:detectLanguage", &[json!("hello")])
				.expect("detect arm")
				.unwrap(),

			Value::Null
		);

		assert_eq!(
			Route("languageDetection:provideLanguageDetectionHints", &[])
				.expect("hints arm")
				.unwrap(),

			json!({ "fileExtensions": { "extensions": [] } })
		);

		assert!(Route("languageDetection:unknown", &[]).is_none());
	}

	use super::*;
}

use serde_json::{Value, json};
