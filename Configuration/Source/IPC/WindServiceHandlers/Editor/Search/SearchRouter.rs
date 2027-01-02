//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Search::SearchRouter: search command router
//!
//! ## Contract
//!
//! - `route(Arc<ApplicationRunTime>, &str, Vec<Value>) -> Option<Result<Value,
//!   String>>`: dispatches `search:findInFiles`, `:textSearch`, `:searchText`
//!   to `FindInFiles`; `search:findFiles`, `:fileSearch`, `:searchFile` to
//!   `FindFiles`; `search:cancel` sets the cancellation flag and aborts the
//!   active task; `search:clearCache` drops the find-files cache
//!   (`WorkspaceProvider::Cache::ClearFindFilesCache::Fn`) and acks;
//!   `search:onDidChangeResult` is the result-change subscription ack.
//! - Refuses any other command by returning `None` (mechanism: `match` `_ =>
//!   None`); `search:cancel` without an id is logged and ignored.
//!
//! ## Limits
//!
//! - `search:cancel` returns `null` even when the id is unknown or already
//!   finished; it does not report cancellation outcome.
//! - `search:onDidChangeResult` only acks the subscription: result-change
//!   events are pushed by the renderer/Cocoon search services, not Mountain.

/// Routes a search command and returns `Some` with the handler result, or
/// `None` when the command is not handled.
pub(crate) async fn route(
	RunTime: Arc<ApplicationRunTime>,

	_command: &str,

	Arguments: Vec<Value>,
) -> Option<Result<Value, String>> {
	match _command {
		Store::Foundation::Vocabulary::IPC::Search::Find_In_Files::Const
		| Store::Foundation::Vocabulary::IPC::Search::Text_Search::Const
		| Store::Foundation::Vocabulary::IPC::Search::Search_Text::Const => {
			dev_log!(
				"search",

				"{}",

				Store::Foundation::Vocabulary::IPC::Search::Find_In_Files::Const
			);

			Some(SearchFindInFiles(RunTime.clone(), Arguments).await)
		},

		Store::Foundation::Vocabulary::IPC::Search::Find_Files::Const
		| Store::Foundation::Vocabulary::IPC::Search::File_Search::Const
		| Store::Foundation::Vocabulary::IPC::Search::Search_File::Const => {
			dev_log!(
				"search",

				"{}",

				Store::Foundation::Vocabulary::IPC::Search::Find_Files::Const
			);

			Some(SearchFindFiles(RunTime.clone(), Arguments).await)
		},

		Store::Foundation::Vocabulary::IPC::Search::Cancel::Const => {
			match Arguments.first().and_then(|V| V.as_u64()) {
				Some(SearchID) => {
					#[cfg(not(feature = "ReactorSearch"))]
					let AbortFound = {
						let Flag = (&RunTime
							.Environment
							.ApplicationState
							.Feature
							.SearchCancellationFlags)
							.read(&SearchID, |_, Flag| Flag.clone());

						match Flag {
							Some(Flag) => {
								let _ = Flag.Cancel();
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

								true
							},

							_ => false,
						}
					};

					#[cfg(feature = "ReactorSearch")]
					let AbortFound = RunTime
						.Environment
						.ApplicationState
						.Feature
						.Search
						.Cancel(SearchID)
						.await
						.AbortFound;

					match AbortFound {
						true => {
							dev_log!(
								"search",

								"search:cancel aborted id={}",

								SearchID
							);
						},

						false => {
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

			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Search:SearchRouter",
				),
			))
		},

		Store::Foundation::Vocabulary::IPC::Search::Clear_Cache::Const => {
			crate::Environment::Workspace::WorkspaceProvider::Cache::ClearFindFilesCache::Fn();

			dev_log!(
				"search",

				"{} cleared the find-files cache",

				Store::Foundation::Vocabulary::IPC::Search::Clear_Cache::Const
			);

			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Search:CacheCleared",
				),
			))
		},

		Store::Foundation::Vocabulary::IPC::Search::On_Did_Change_Result::Const => {
			dev_log!(
				"search-verbose",

				"{} subscription ack",

				Store::Foundation::Vocabulary::IPC::Search::On_Did_Change_Result::Const
			);

			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Search:EventAck",
				),
			))
		},

		_ => None,
	}
}

use std::sync::Arc;

use serde_json::Value;

use super::*;
use crate::{
	IPC::WindServiceHandlers::Editor::Search::{
		FindFiles::Fn as SearchFindFiles,
		FindInFiles::Fn::Fn as SearchFindInFiles,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
