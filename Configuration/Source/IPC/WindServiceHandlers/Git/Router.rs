//! # Mountain::IPC::WindServiceHandlers::Git::Router
//!
//! ## What this is
//!
//! Git command router: dispatches `git:exec`, `:clone`, `:pull`, `:checkout`,
//! `:revParse`, `:fetch`, `:revListCount`, `:cancel` and `:isAvailable` via
//! `Backplane::Routes!` on the `"git"` log channel.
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

	Backplane::Routes! {
		Match: command,

		Log: dev_log,

		Channel: "git",

		Rows: {
			"git:exec" => Some(HandleExec(Arguments).await),

			"git:clone" => Some(HandleClone(Arguments).await),

			"git:pull" => Some(HandlePull(Arguments).await),

			"git:checkout" => Some(HandleCheckout(Arguments).await),

			"git:revParse" => Some(HandleRevParse(Arguments).await),

			"git:fetch" => Some(HandleFetch(Arguments).await),

			"git:revListCount" => Some(HandleRevListCount(Arguments).await),

			"git:cancel" => Some(HandleCancel(Arguments).await),

			"git:isAvailable" => Some(HandleIsAvailable(Arguments).await),
		},

		Fallback: None,
	}
}
