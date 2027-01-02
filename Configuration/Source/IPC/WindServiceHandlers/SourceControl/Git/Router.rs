//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Router: dispatch git wire methods
//!
//! ## Contract
//!
//! - `route(ApplicationHandle, RunTime, command, Arguments) ->
//!   Option<Result<Value, String>>`: dispatches `git:exec`, `git:clone`,
//!   `git:pull`, `git:push`, `git:checkout`, `git:revParse`, `git:fetch`,
//!   `git:revListCount`, `git:cancel` and `git:isAvailable` via
//!   `Compositional::Routes!` on the `"git"` log channel.
//! - Refuses any other command by returning `None` so the caller falls through
//!   (mechanism: macro `Fallback`).
//!
//! ## Limits
//!
//! - `ApplicationHandle` and `RunTime` are accepted but ignored; handlers
//!   receive only `Arguments`.
//! - Dispatch matches the exact wire string; there is no prefix or alias
//!   matching.

/// Routes git commands, returning `Some(result)` for handled commands and
/// `None` otherwise.
///
/// # Errors
///
/// Returns `Some(Err)` when the matched handler returns an error string.
pub(crate) async fn route(
	ApplicationHandle: tauri::AppHandle,

	RunTime: Arc<ApplicationRunTime>,

	command: &str,

	Arguments: Vec<Value>,
) -> Option<Result<Value, String>> {
	let _ = ApplicationHandle;

	let _ = RunTime;

	Compositional::Routes! {
		Match: command,

		Log: dev_log,

		Channel: "git",

		Rows: {
			Store::Foundation::Vocabulary::IPC::Git::Exec::Const => Some(HandleExec(Arguments).await),

			Store::Foundation::Vocabulary::IPC::Git::Clone::Const => Some(HandleClone(Arguments).await),

			Store::Foundation::Vocabulary::IPC::Git::Pull::Const => Some(HandlePull(Arguments).await),

			Store::Foundation::Vocabulary::IPC::Git::Push::Const => Some(HandlePush(Arguments).await),

			Store::Foundation::Vocabulary::IPC::Git::Checkout::Const => Some(HandleCheckout(Arguments).await),

			Store::Foundation::Vocabulary::IPC::Git::Rev_Parse::Const => Some(HandleRevParse(Arguments).await),

			Store::Foundation::Vocabulary::IPC::Git::Fetch::Const => Some(HandleFetch(Arguments).await),

			Store::Foundation::Vocabulary::IPC::Git::Rev_List_Count::Const => Some(HandleRevListCount(Arguments).await),

			Store::Foundation::Vocabulary::IPC::Git::Cancel::Const => Some(HandleCancel(Arguments).await),

			Store::Foundation::Vocabulary::IPC::Git::Is_Available::Const => Some(HandleIsAvailable(Arguments).await),
		},

		Fallback: None,
	}
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::SourceControl::Git::Handle::{
		HandleCancel::Fn as HandleCancel,
		HandleCheckout::Fn as HandleCheckout,
		HandleClone::Fn as HandleClone,
		HandleExec::Fn as HandleExec,
		HandleFetch::Fn as HandleFetch,
		HandleIsAvailable::Fn as HandleIsAvailable,
		HandlePull::Fn as HandlePull,
		HandlePush::Fn as HandlePush,
		HandleRevListCount::Fn as HandleRevListCount,
		HandleRevParse::Fn as HandleRevParse,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
