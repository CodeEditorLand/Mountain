//! Search command router - delegates all `search:*` IPC commands.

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

/// Routes search commands. Returns Some(result) for handled commands, None
/// otherwise.
pub(crate) async fn route(
	RunTime:Arc<ApplicationRunTime>,

	_command:&str,

	Arguments:Vec<Value>,
) -> Option<Result<Value, String>> {
	match _command {
		"search:findInFiles" | "search:textSearch" | "search:searchText" => {
			dev_log!("search", "search:findInFiles");

			Some(SearchFindInFiles(RunTime.clone(), Arguments).await)
		},

		"search:findFiles" | "search:fileSearch" | "search:searchFile" => {
			dev_log!("search", "search:findFiles");

			Some(SearchFindFiles(RunTime.clone(), Arguments).await)
		},

		"search:cancel" => {
			match Arguments.first().and_then(|V| V.as_u64()) {
				Some(SearchID) => {
					let Flags = &RunTime
						.Environment
						.ApplicationState
						.Feature
						.SearchCancellationFlags;

					let Flag = Flags.read(&SearchID, |_, Flag| Flag.clone());

					if let Some(Flag) = Flag {
						Flag.store(
							true,
							std::sync::atomic::Ordering::Relaxed,
						);
					}

					let ActiveSearches = &RunTime
						.Environment
						.ApplicationState
						.Feature
						.ActiveSearches;

					match ActiveSearches.remove(&SearchID) {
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

			Some(Ok(Value::Null))
		},

		"search:clearCache" | "search:onDidChangeResult" => {
			dev_log!("search", "{} (stub-ack)", _command);

			Some(Ok(Value::Null))
		},

		_ => None,
	}
}
