//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::History: dispatch history wire methods
//!
//! ## Contract
//!
//! - `route(RunTime, command, Arguments) -> Option<Result<Value, String>>`:
//!   dispatches `history:goBack`, `history:goForward`, `history:canGoBack`,
//!   `history:canGoForward`, `history:push`, `history:clear` and
//!   `history:getStack` via `Compositional::Routes!` on the `"history"` log
//!   channel.
//! - Refuses any other command by returning `None` so the caller's chain
//!   continues (mechanism: macro `Fallback`).
//!
//! ## Limits
//!
//! - Only `history:push` receives `Arguments`; the other handlers take the run
//!   time only.
//! - Dispatch matches the exact wire string; there is no prefix or alias
//!   matching.

/// Routes history commands, returning `Some(result)` for handled commands
/// and `None` otherwise.
///
/// # Errors
///
/// Returns `Some(Err)` when the matched handler returns an error string.
pub(crate) async fn route(
	RunTime: Arc<ApplicationRunTime>,

	command: &str,

	Arguments: Vec<Value>,
) -> Option<Result<Value, String>> {
	Compositional::Routes! {
		Match: command,

		Log: dev_log,

		Channel: "history",

		Rows: {
			Store::Foundation::Vocabulary::IPC::History::Go_Back::Const => Some(HistoryGoBack(RunTime.clone()).await),

			Store::Foundation::Vocabulary::IPC::History::Go_Forward::Const => Some(HistoryGoForward(RunTime.clone()).await),

			Store::Foundation::Vocabulary::IPC::History::Can_Go_Back::Const => Some(HistoryCanGoBack(RunTime.clone()).await),

			Store::Foundation::Vocabulary::IPC::History::Can_Go_Forward::Const => Some(HistoryCanGoForward(RunTime.clone()).await),

			Store::Foundation::Vocabulary::IPC::History::Push::Const => Some(HistoryPush(RunTime.clone(), Arguments).await),

			Store::Foundation::Vocabulary::IPC::History::Clear::Const => Some(HistoryClear(RunTime.clone()).await),

			Store::Foundation::Vocabulary::IPC::History::Get_Stack::Const => Some(HistoryGetStack(RunTime.clone()).await),
		},

		Fallback: None,
	}
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Workspace::Navigation::History::{
		HistoryCanGoBack::Fn as HistoryCanGoBack,
		HistoryCanGoForward::Fn as HistoryCanGoForward,
		HistoryClear::Fn as HistoryClear,
		HistoryGetStack::Fn as HistoryGetStack,
		HistoryGoBack::Fn as HistoryGoBack,
		HistoryGoForward::Fn as HistoryGoForward,
		HistoryPush::Fn as HistoryPush,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
