//! # Mountain::IPC::WindServiceHandlers::SharedWebContentExtractor: web content extractor channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `sharedWebContentExtractor:readImage` with `null` (no shared web content
//!   extractor is available in this host) and returns `None` for every other
//!   command.
//! - `MUST` return `null` rather than fabricating image bytes.
//!
//! ## Limits
//!
//! - Does not decode, fetch or extract images from web content.
//! - Arguments are ignored.

use serde_json::Value;

/// Dispatches one `sharedWebContentExtractor:*` command, or `None` when
/// unknown.
pub fn Route(
	Command:&str,

	_Arguments:&[Value],
) -> Option<Result<Value, String>> {
	match Command {
		"sharedWebContentExtractor:readImage" => Some(Ok(Value::Null)),

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	use super::*;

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
}
