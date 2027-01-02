//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Search::FindInFiles::Fn::Fn: find text in files

/// Runs a text search described by an object query or positional arguments
/// and returns the provider's JSON result, or `[]` when cancelled.
///
/// # Errors
///
/// Returns `Err` when no pattern or query object is supplied, when the
/// provider fails, or when the spawned task joins with a non-cancel error.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	mut Arguments: Vec<Value>,
) -> Result<Value, String> {
	let (QueryValue, mut OptionsValue, ClientID, Offset) = if Arguments
		.first()
		.map(|V| V.is_object())
		.unwrap_or(false)
	{
		let ClientID =
			Arguments.get(1).and_then(Value::as_str).map(str::to_owned);

		(
			Arguments.remove(0),
			Arguments.first().cloned().unwrap_or(Value::Null),
			ClientID,
			Arguments.get(2).and_then(Value::as_u64),
		)
	} else {
		match Arguments.first().and_then(|V| V.as_str()).map(str::to_owned) {
			Some(Pattern) => {
				let ClientID =
					Arguments.get(8).and_then(Value::as_str).map(str::to_owned);

				let Offset = Arguments.get(9).and_then(Value::as_u64);

				let IsRegex = ArgBool(&Arguments, 1);

				let IsCase = ArgBool(&Arguments, 2);

				let IsWord = ArgBool(&Arguments, 3);

				// Positional wire shape (Wind's Effect SearchService):
				// [pattern, isRegex, isCaseSensitive, isWordMatch, include,
				// exclude, maxResults]; slots 8 and 9 carry optional clientID
				// and offset. include/exclude accept both a single glob
				// string and a string[].
				let mut Options = serde_json::Map::new();

				match NormalizeGlobArgument(Arguments.get(4)) {
					Some(Include) => {
						Options.insert(
							"include".to_string(),
							Value::Array(Include),
						);
					},

					None => {},
				}

				match NormalizeGlobArgument(Arguments.get(5)) {
					Some(Exclude) => {
						Options.insert(
							"exclude".to_string(),
							Value::Array(Exclude),
						);
					},

					None => {},
				}

				match Arguments.get(6).and_then(|V| V.as_u64()) {
					Some(MaxResults) => {
						Options.insert(
							"maxResults".to_string(),
							json!(MaxResults),
						);
					},

					None => {},
				}

				(
					json!({
						"isCaseSensitive": IsCase,
						"isRegExp": IsRegex,
						"isWordMatch": IsWord,
						"pattern": Pattern,
					}),
					Value::Object(Options),
					ClientID,
					Offset,
				)
			},

			_ => {
				return Err("search:findInFiles requires pattern or \
				            TextSearchQuery"
					.to_string());
			},
		}
	};

	// Mint a stable search_id for this call so `search:cancel` can
	// abort the in-flight task without a race against future searches.
	#[cfg(not(feature = "ReactorSearch"))]
	let SearchID = RunTime
		.Environment
		.ApplicationState
		.Feature
		.SearchIDCounter
		.fetch_add(1, AtomicOrdering::Relaxed);

	#[cfg(feature = "ReactorSearch")]
	let SearchID =
		RunTime.Environment.ApplicationState.Feature.Search.NextID().await;

	// Register the cooperative cancellation scope and thread the id into the
	// options payload (`__searchId`). The provider's synchronous ripgrep walk
	// polls the scope handle per entry - the task-level abort below only lands
	// at an await point, which the walk never reaches.

	let CancellationFlag = Hosted::Time::Scope::Scope::New();

	#[cfg(not(feature = "ReactorSearch"))]
	// swallow-policy: justified: search-flag map insert returns the replaced
	// entry; not a failure
	let _ = RunTime
		.Environment
		.ApplicationState
		.Feature
		.SearchCancellationFlags
		.insert(SearchID, CancellationFlag);

	#[cfg(feature = "ReactorSearch")]
	RunTime
		.Environment
		.ApplicationState
		.Feature
		.Search
		.RegisterFlag(SearchID, CancellationFlag)
		.await;

	// Publish the internal id so a `Cancel` envelope naming this request's
	// correlation id can flip the flag the ripgrep walk polls per entry - and
	// abort the task below - instead of waiting for the walk to finish.
	crate::IPC::Cancellation::BindCurrent::Fn(
		crate::IPC::Cancellation::State::Target::Enum::Search(SearchID),
	);

	if !OptionsValue.is_object() {
		OptionsValue = json!({});
	}

	match OptionsValue.as_object_mut() {
		Some(Object) => {
			Object.insert("__searchId".to_string(), json!(SearchID));

			match ClientID {
				Some(Client) if !Client.is_empty() => {
					Object.insert("clientID".to_string(), json!(Client));
				},

				_ => {},
			}

			match Offset {
				Some(Start) if Start > 0 => {
					Object.insert("offset".to_string(), json!(Start));
				},

				_ => {},
			}
		},

		None => {},
	}

	dev_log!(
		"search",
		"search:textSearch id={} delegating to SearchProvider::TextSearch",
		SearchID
	);

	// Clone what the spawned task needs before moving into the closure.
	let Environment = RunTime.Environment.clone();

	let Handle = Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move { Environment.TextSearch(QueryValue, OptionsValue).await },
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");

	#[cfg(not(feature = "ReactorSearch"))]
	// swallow-policy: justified: active-search map insert returns the replaced
	// handle; not a failure
	let _ = RunTime
		.Environment
		.ApplicationState
		.Feature
		.ActiveSearches
		.insert(SearchID, Handle.abort_handle());

	#[cfg(feature = "ReactorSearch")]
	RunTime
		.Environment
		.ApplicationState
		.Feature
		.Search
		.RegisterActive(SearchID, Handle.abort_handle())
		.await;

	let Result = Handle.await;

	// Clean up regardless of outcome.
	#[cfg(not(feature = "ReactorSearch"))]
	{
		let _ = RunTime
			.Environment
			.ApplicationState
			.Feature
			.ActiveSearches
			.remove(&SearchID);

		let _ = RunTime
			.Environment
			.ApplicationState
			.Feature
			.SearchCancellationFlags
			.remove(&SearchID);
	}

	#[cfg(feature = "ReactorSearch")]
	RunTime.Environment.ApplicationState.Feature.Search.Finish(SearchID).await;

	use Common::{Search, Search::WorkbenchSearch as _};

	match Result {
		Ok(Ok(Value)) => Ok(Value),

		Ok(Err(Failure)) => Err(Failure.to_string()),

		// Task was aborted via search:cancel - return empty results.
		Err(JoinError) if JoinError.is_cancelled() => {
			dev_log!("search", "search:textSearch id={} cancelled", SearchID);

			// Same page shape the engine emits: `{ files, limitHit, messages
			// }`.
			Ok(json!({ "files": [], "limitHit": false, "messages": [] }))
		},

		Err(JoinError) => Err(JoinError.to_string()),
	}
}

use std::sync::{Arc, atomic::Ordering as AtomicOrdering};

use serde_json::{Value, json};

use super::NormalizeGlobArgument::Fn as NormalizeGlobArgument;

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgBool::Fn as ArgBool,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
