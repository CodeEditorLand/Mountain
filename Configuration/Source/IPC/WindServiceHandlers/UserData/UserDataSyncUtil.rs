//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSyncUtil: user data sync util channel
//!
//! ## Contract
//!
//! - Settings Sync is explicitly disabled in Land (see `UserDataSync`): the
//!   stock workbench never runs a sync task, so no sync-util caller exists.
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `userDataSyncUtil:*`:
//!   - `resolveDefaultIgnoredSettings`, `resolveUserKeybindings` and
//!     `resolveFormattingOptions` → `Err` naming the method and stating that
//!     Settings Sync is disabled because no sync store, account or token is
//!     configured; returning host defaults would silently pretend the
//!     renderer-backed `IUserDataSyncUtilService` exists;
//!   - unknown `userDataSyncUtil:*` commands return `None`.
//! - `MUST NOT` fabricate keybindings, ignored settings or formatting options
//!   when the renderer-backed sync util service is absent.
//!
//! ## Limits
//!
//! - Does not resolve keybindings, parse settings files or read editor
//!   configuration; Land has no sync util service because Settings Sync is
//!   disabled.
//! - Arguments are ignored.

/// Dispatches one `userDataSyncUtil:*` command, or `None` when unknown.
pub fn Route(
	Command:&str,

	_Arguments:&[Value],
) -> Option<Result<Value, String>> {
	match Command {
		"userDataSyncUtil:resolveDefaultIgnoredSettings"
		| "userDataSyncUtil:resolveUserKeybindings"
		| "userDataSyncUtil:resolveFormattingOptions" => {
			Some(super::UserDataSync::Refuse(Command))
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	#[test]
	fn UserDataSyncUtil_Refuses_When_Disabled() {
		for Command in [
			"userDataSyncUtil:resolveDefaultIgnoredSettings",
			"userDataSyncUtil:resolveUserKeybindings",
			"userDataSyncUtil:resolveFormattingOptions",
		] {
			let Error = Route(Command, &[])
				.expect("util arm")
				.err()
				.unwrap_or_else(|| panic!("{Command} must be refused"));

			assert!(
				Error.contains("Settings Sync is disabled"),
				"{Command} refusal must name the disabled feature: {Error}"
			);
		}

		assert!(Route("userDataSyncUtil:unknown", &[]).is_none());
	}

	use super::*;
}

use serde_json::Value;

