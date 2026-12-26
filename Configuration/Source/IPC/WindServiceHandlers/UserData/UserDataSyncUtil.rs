//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSyncUtil: user data sync util channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `userDataSyncUtil:*`:
//!   - `userDataSyncUtil:resolveDefaultIgnoredSettings()`: `[]`;
//!   - `userDataSyncUtil:resolveUserKeybindings()`: `{}` (no user keybinding
//!     file is parsed here);
//!   - `userDataSyncUtil:resolveFormattingOptions()`: the default formatting
//!     options `{ eol: "\n", insertSpaces: true, tabSize: 4 }`;
//!   - unknown `userDataSyncUtil:*` commands return `None`.
//! - `MUST` return the documented defaults rather than reading or mutating user
//!   configuration.
//!
//! ## Limits
//!
//! - Does not parse `keybindings.json`, settings files or editor config; the
//!   values are the host defaults.
//! - Arguments are ignored.

/// Dispatches one `userDataSyncUtil:*` command, or `None` when unknown.
pub fn Route(
	Command:&str,

	_Arguments:&[Value],
) -> Option<Result<Value, String>> {

	match Command {
		"userDataSyncUtil:resolveDefaultIgnoredSettings" => Some(Ok(json!([]))),

		"userDataSyncUtil:resolveUserKeybindings" => Some(Ok(json!({}))),

		"userDataSyncUtil:resolveFormattingOptions" => {
			Some(Ok(json!({
				"eol": "\n",
				"insertSpaces": true,
				"tabSize": 4,
			})))
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	#[test]
	fn UserDataSyncUtil_Returns_Defaults() {
		assert_eq!(
			Route("userDataSyncUtil:resolveDefaultIgnoredSettings", &[])
				.expect("ignored arm")
				.unwrap(),

			json!([])
		);

		assert_eq!(
			Route("userDataSyncUtil:resolveUserKeybindings", &[])
				.expect("keybindings arm")
				.unwrap(),

			json!({})
		);

		assert_eq!(
			Route("userDataSyncUtil:resolveFormattingOptions", &[])
				.expect("formatting arm")
				.unwrap(),

			json!({ "eol": "\n", "insertSpaces": true, "tabSize": 4 })
		);

		assert!(Route("userDataSyncUtil:unknown", &[]).is_none());
	}

	use super::*;
}

use serde_json::{Value, json};
