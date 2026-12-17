//! # Mountain::IPC::WindServiceHandlers::History::HistoryRouter
//!
//! ## What this is
//!
//! Navigation history command router: dispatches `history:goBack`,
//! `:goForward`, `:canGoBack`, `:canGoForward`, `:push`, `:clear` and
//! `:getStack` via `Backplane::Routes!` on the `"history"` log channel.
//!
//! ## What it refuses
//!
//! - Any other command: fallback `None`.

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Navigation::{
		HistoryCanGoBack::Fn as HistoryCanGoBack,
		HistoryCanGoForward::Fn as HistoryCanGoForward,
		HistoryClear::Fn as HistoryClear,
		HistoryGetStack::Fn as HistoryGetStack,
		HistoryGoBack::Fn as HistoryGoBack,
		HistoryGoForward::Fn as HistoryGoForward,
		HistoryPush::Fn as HistoryPush,
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Routes history commands. Returns Some(result) for handled commands,
/// None otherwise.
pub(crate) async fn route(
	RunTime:Arc<ApplicationRunTime>,

	command:&str,

	Arguments:Vec<Value>,
) -> Option<Result<Value, String>> {
	Backplane::Routes! {
		Match: command,

		Log: dev_log,

		Channel: "history",

		Rows: {
			"history:goBack" => Some(HistoryGoBack(RunTime.clone()).await),

			"history:goForward" => Some(HistoryGoForward(RunTime.clone()).await),

			"history:canGoBack" => Some(HistoryCanGoBack(RunTime.clone()).await),

			"history:canGoForward" => Some(HistoryCanGoForward(RunTime.clone()).await),

			"history:push" => Some(HistoryPush(RunTime.clone(), Arguments).await),

			"history:clear" => Some(HistoryClear(RunTime.clone()).await),

			"history:getStack" => Some(HistoryGetStack(RunTime.clone()).await),
		},

		Fallback: None,
	}
}
