//! # Mountain::IPC::WindServiceHandlers::History
//!
//! ## What this is
//!
//! Navigation history command router: dispatches `history:goBack`,
//! `:goForward`, `:canGoBack`, `:canGoForward`, `:push`, `:clear` and
//! `:getStack` via `Connective::Routes!` on the `"history"` log channel.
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
	Connective::Routes! {
		Match: command,

		Log: dev_log,

		Channel: "history",

		Rows: {
			Store::Vocabulary::IPC::History_Go_Back => Some(HistoryGoBack(RunTime.clone()).await),

			Store::Vocabulary::IPC::History_Go_Forward => Some(HistoryGoForward(RunTime.clone()).await),

			Store::Vocabulary::IPC::History_Can_Go_Back => Some(HistoryCanGoBack(RunTime.clone()).await),

			Store::Vocabulary::IPC::History_Can_Go_Forward => Some(HistoryCanGoForward(RunTime.clone()).await),

			Store::Vocabulary::IPC::History_Push => Some(HistoryPush(RunTime.clone(), Arguments).await),

			Store::Vocabulary::IPC::History_Clear => Some(HistoryClear(RunTime.clone()).await),

			Store::Vocabulary::IPC::History_Get_Stack => Some(HistoryGetStack(RunTime.clone()).await),
		},

		Fallback: None,
	}
}
