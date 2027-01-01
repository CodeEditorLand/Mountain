//! # LibraryMountain::IPC::WindServiceHandlers::Telemetry::BrowserViewGroup: browser view group channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `browserViewGroup:getBrowserViews` with an empty JSON array and returns
//!   `None` for every other command.
//! - `MUST` return `[]` because Mountain hosts one Tauri webview per window and
//!   has no Electron `BrowserView` instances to list (mechanism: no view
//!   registry exists).
//!
//! ## Limits
//!
//! - Does not create, attach, resize or destroy browser views; those methods
//!   are not part of the channel's declared surface.
//! - Arguments are ignored.

/// Dispatches one `browserViewGroup:*` command, or `None` when unknown.
pub fn Route(
	Command: &str,

	_Arguments: &[Value],
) -> Option<Result<Value, String>> {
	match Command {
		"browserViewGroup:getBrowserViews" => Some(Ok(json!([]))),

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	#[test]
	fn BrowserViewGroup_Reports_No_Views() {
		assert_eq!(
			Route("browserViewGroup:getBrowserViews", &[])
				.expect("getBrowserViews arm")
				.expect("ok"),
			json!([])
		);

		assert!(Route("browserViewGroup:unknown", &[]).is_none());
	}

	use super::*;
}

use serde_json::{Value, json};
