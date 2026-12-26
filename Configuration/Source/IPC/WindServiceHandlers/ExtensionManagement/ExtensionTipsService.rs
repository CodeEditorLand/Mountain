//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionTipsService: extension tips channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `extensionTipsService:*`:
//!   - `getImportantExecutableBasedTips`, `getOtherExecutableBasedTips`,
//!     `getAllWorkSpacesTips`, `getConfigBasedTips`,
//!     `getImportantExecutableBasedTipsForExecutable`: `[]` (no tips provider
//!     is configured in this host);
//!   - unknown `extensionTipsService:*` commands return `None`.
//! - `MUST` report empty tip lists rather than inventing recommendations.
//!
//! ## Limits
//!
//! - Does not scan workspaces, executables or configuration for extension tips.
//! - Arguments are ignored.

/// Dispatches one `extensionTipsService:*` command, or `None` when unknown.
pub fn Route(
	Command:&str,

	_Arguments:&[Value],
) -> Option<Result<Value, String>> {

	match Command {
		"extensionTipsService:getImportantExecutableBasedTips"
		| "extensionTipsService:getOtherExecutableBasedTips"
		| "extensionTipsService:getAllWorkSpacesTips"
		| "extensionTipsService:getConfigBasedTips"
		| "extensionTipsService:getImportantExecutableBasedTipsForExecutable" => {
			Some(Ok(json!([])))
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	#[test]
	fn ExtensionTipsService_Reports_No_Tips() {
		for Method in [
			"getImportantExecutableBasedTips",

			"getOtherExecutableBasedTips",

			"getAllWorkSpacesTips",

			"getConfigBasedTips",

			"getImportantExecutableBasedTipsForExecutable",
		] {
			assert_eq!(
				Route(&format!("extensionTipsService:{Method}"), &[])
					.expect("tips arm")
					.unwrap(),

				json!([])
			);
		}

		assert!(Route("extensionTipsService:unknown", &[]).is_none());
	}

	use super::*;
}

use serde_json::{Value, json};
