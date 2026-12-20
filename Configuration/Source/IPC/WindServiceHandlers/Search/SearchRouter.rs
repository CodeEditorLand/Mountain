//! # Mountain::IPC::WindServiceHandlers::Search::SearchRouter: search command router
//!
//! ## Contract
//!
//! - `route(Arc<ApplicationRunTime>, &str, Vec<Value>) -> Option<Result<Value,
//!   String>>`: dispatches `search:findInFiles`, `:textSearch`, `:searchText`
//!   to `FindInFiles`; `search:findFiles`, `:fileSearch`, `:searchFile` to
//!   `FindFiles`; `search:cancel` sets the cancellation flag and aborts the
//!   active task; `search:clearCache` and `search:onDidChangeResult` are
//!   stub-acks returning `null`.
//! - Refuses any other command by returning `None` (mechanism: `match` `_ =>
//!   None`); `search:cancel` without an id is logged and ignored.
//!
//! ## Limits
//!
//! - `search:cancel` returns `null` even when the id is unknown or already
//!   finished; it does not report cancellation outcome.
//! - Stub-acks perform no cache or result work.

use std::sync::Arc;

use serde_json::Value;

use super::*;
use crate::{
	IPC::WindServiceHandlers::Search::{
		FindFiles::Fn as SearchFindFiles,
		FindInFiles::Fn as SearchFindInFiles,
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Routes a search command and returns `Some` with the handler result, or
/// `None` when the command is not handled.
pub(crate) async fn route(
	RunTime:Arc<ApplicationRunTime>,

	_command:&str,

	Arguments:Vec<Value>,
) -> Option<Result<Value, String>> {
	match _command {
		Store::Vocabulary::IPC::Search_Find_In_Files
		| Store::Vocabulary::IPC::Search_Text_Search
		| Store::Vocabulary::IPC::Search_Search_Text => {
			dev_log!(
				"search",
				"{}",
				Store::Vocabulary::IPC::Search_Find_In_Files
			);

			Some(SearchFindInFiles(RunTime.clone(), Arguments).await)
		},

		Store::Vocabulary::IPC::Search_Find_Files
		| Store::Vocabulary::IPC::Search_File_Search
		| Store::Vocabulary::IPC::Search_Search_File => {
			dev_log!("search", "{}", Store::Vocabulary::IPC::Search_Find_Files);

			Some(SearchFindFiles(RunTime.clone(), Arguments).await)
		},

		Store::Vocabulary::IPC::Search_Cancel => {
			match Arguments.first().and_then(|V| V.as_u64()) {
				Some(SearchID) => {
					let Flag = (&RunTime
						.Environment
						.ApplicationState
						.Feature
						.SearchCancellationFlags)
						.read(&SearchID, |_, Flag| Flag.clone());

					match Flag {
						Some(Flag) => {
							Flag.store(
								true,
								std::sync::atomic::Ordering::Relaxed,
							);
						},

						None => {},
					}

					match (&RunTime
						.Environment
						.ApplicationState
						.Feature
						.ActiveSearches)
						.remove(&SearchID)
					{
						Some(Handle) => {
							Handle.abort();

							dev_log!(
								"search",
								"search:cancel aborted id={}",
								SearchID
							);
						},

						_ => {
							dev_log!(
								"search",
								"search:cancel id={} not found (already done?)",
								SearchID
							);
						},
					}
				},

				None => {
					dev_log!("search", "search:cancel (no id, ignoring)");
				},
			}

			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"Search:SearchRouter",
			)))
		},

		Store::Vocabulary::IPC::Search_Clear_Cache
		| Store::Vocabulary::IPC::Search_On_Did_Change_Result => {
			dev_log!("search", "{} (stub-ack)", _command);

			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"Search:SearchRouter",
			)))
		},

		_ => None,
	}
}
