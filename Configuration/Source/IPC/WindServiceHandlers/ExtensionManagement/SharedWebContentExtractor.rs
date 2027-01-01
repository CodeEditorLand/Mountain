//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::SharedWebContentExtractor: web content extractor channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `sharedWebContentExtractor:readImage` with the typed acknowledgement
//!   `SharedWebContentExtractor:ReadImage` (yielding `null`; no shared web
//!   content extractor is available in this host) and returns `None` for every
//!   other command.
//! - `MUST` acknowledge with `null` rather than fabricating image bytes.
//!
//! ## Limits
//!
//! - Does not decode, fetch or extract images from web content.
//! - Arguments are ignored.

/// Dispatches one `sharedWebContentExtractor:*` command, or `None` when
/// unknown.
pub fn Route(
	Command:&str,

	_Arguments:&[Value],
) -> Option<Result<Value, String>> {

	match Command {
		"sharedWebContentExtractor:readImage" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"SharedWebContentExtractor:ReadImage",
				),
			))
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	#[test]
	fn SharedWebContentExtractor_Reports_No_Image() {
		assert_eq!(
			Route(
				"sharedWebContentExtractor:readImage",

				&[serde_json::json!("u")]
			)
			.expect("readImage arm")
			.unwrap(),

			Value::Null
		);

		assert!(Route("sharedWebContentExtractor:unknown", &[]).is_none());
	}

	use super::*;
}

use serde_json::Value;
