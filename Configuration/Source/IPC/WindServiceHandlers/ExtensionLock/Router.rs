//! # Mountain::IPC::WindServiceHandlers::ExtensionLock::Router
//!
//! ## What this is
//!
//! Extension-lock command router: dispatches `extensionLock:acquire` and
//! `extensionLock:release` to the sibling atomic handlers.
//!
//! ## What it refuses
//!
//! - Any other command: `None`.

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::ExtensionLock::{
		Acquire::Fn as Acquire,
		Release::Fn as Release,
	},
	dev_log,
};

/// Routes extension-lock commands. Returns `Some(result)` for handled
/// commands, `None` otherwise.
pub(crate) async fn route(
	command:&str,

	Arguments:Vec<Value>,
) -> Option<Result<Value, String>> {
	match command {
		Store::Vocabulary::IPC::Extension_Lock_Acquire => {
			dev_log!("extensionLock", "{}", command);

			Some(Acquire(Arguments).await)
		},

		Store::Vocabulary::IPC::Extension_Lock_Release => {
			dev_log!("extensionLock", "{}", command);

			Some(Release(Arguments).await)
		},

		_ => None,
	}
}
