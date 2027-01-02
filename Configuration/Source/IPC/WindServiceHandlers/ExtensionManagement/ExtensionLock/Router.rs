//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Router: extension-lock
//! command dispatch
//!
//! ## Contract
//!
//! - `route(command:&str, Arguments:Vec<Value>) -> Option<Result<Value,
//!   String>>`: dispatches `extensionLock:acquire` to
//!   `Acquire::Dispatch::Fn::Fn` and `extensionLock:release` to
//!   `Release::Fn::Fn`, returning `Some` with the handler result.
//! - `MUST` return `None` for every other command (mechanism: `match` with `_
//!   => None`).
//!
//! ## Limits
//!
//! - Does not validate the argument list; the handlers own parameter checks.
//! - Logs the command name through `dev_log!` before dispatch.

/// Routes extension-lock commands. Returns `Some(result)` for handled
/// commands, `None` otherwise.
pub(crate) async fn route(
	command: &str,

	Arguments: Vec<Value>,
) -> Option<Result<Value, String>> {
	match command {
		Store::Foundation::Vocabulary::IPC::Extension_Lock::Acquire::Const => {
			dev_log!("extensionLock", "{}", command);

			Some(Acquire(Arguments).await)
		},

		Store::Foundation::Vocabulary::IPC::Extension_Lock::Release::Const => {
			dev_log!("extensionLock", "{}", command);

			Some(Release(Arguments).await)
		},

		_ => None,
	}
}

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::{
		Acquire::Dispatch::Fn::Fn as Acquire,
		Release::Fn::Fn as Release,
	},
	dev_log,
};
