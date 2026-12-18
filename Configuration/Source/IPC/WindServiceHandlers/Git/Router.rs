//! # Mountain::IPC::WindServiceHandlers::Git::Router
//!
//! ## What this is
//!
//! Git command router: dispatches `git:exec`, `:clone`, `:pull`, `:push`,
//! `:checkout`, `:revParse`, `:fetch`, `:revListCount`, `:cancel` and
//! `:isAvailable` via `Connective::Routes!` on the `"git"` log channel.
//!
//! ## What it refuses
//!
//! - Any other command: fallback `None` so the caller falls through.

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Git::{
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
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Routes git commands. Returns Some(result) for handled commands,
/// None otherwise (caller falls through to next dispatch arm).
pub(crate) async fn route(
	ApplicationHandle:tauri::AppHandle,

	RunTime:Arc<ApplicationRunTime>,

	command:&str,

	Arguments:Vec<Value>,
) -> Option<Result<Value, String>> {
	let _ = ApplicationHandle;

	let _ = RunTime;

	Connective::Routes! {
		Match: command,

		Log: dev_log,

		Channel: "git",

		Rows: {
			Store::Vocabulary::IPC::Git_Exec => Some(HandleExec(Arguments).await),

			Store::Vocabulary::IPC::Git_Clone => Some(HandleClone(Arguments).await),

			Store::Vocabulary::IPC::Git_Pull => Some(HandlePull(Arguments).await),

			Store::Vocabulary::IPC::Git_Push => Some(HandlePush(Arguments).await),

			Store::Vocabulary::IPC::Git_Checkout => Some(HandleCheckout(Arguments).await),

			Store::Vocabulary::IPC::Git_Rev_Parse => Some(HandleRevParse(Arguments).await),

			Store::Vocabulary::IPC::Git_Fetch => Some(HandleFetch(Arguments).await),

			Store::Vocabulary::IPC::Git_Rev_List_Count => Some(HandleRevListCount(Arguments).await),

			Store::Vocabulary::IPC::Git_Cancel => Some(HandleCancel(Arguments).await),

			Store::Vocabulary::IPC::Git_Is_Available => Some(HandleIsAvailable(Arguments).await),
		},

		Fallback: None,
	}
}
