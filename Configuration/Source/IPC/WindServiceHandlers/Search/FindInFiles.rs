//! # Mountain::IPC::WindServiceHandlers::Search::FindInFiles
//!
//! ## What this is
//!
//! Wire method `search:findInFiles`/`:textSearch`: accepts an object query or
//! the positional `[pattern, isRegex, isCaseSensitive, isWordMatch, include,
//! exclude, maxResults]` shape (glob string or array), mints a `search_id`,
//! registers a cooperative cancellation flag and abort handle, spawns the
//! search as an abortable task and returns its result (empty array when
//! cancelled).
//!
//! ## What it refuses
//!
//! - No pattern/query object: `"search:findInFiles requires pattern or
//!   TextSearchQuery"`; provider/join errors: strings.

use std::sync::{Arc, atomic::Ordering as AtomicOrdering};

use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Utilities::JSONValueHelpers::ArgBool,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Normalizes a positional include/exclude argument that arrives as either a
/// single glob string or a `string[]` into a JSON array of non-empty glob
/// strings. Returns `None` when nothing usable remains.
fn NormalizeGlobArgument(Argument:Option<&Value>) -> Option<Vec<Value>> {
	match Argument {
		Some(Value::String(Pattern)) if !Pattern.is_empty() => {
			Some(vec![Value::String(Pattern.clone())])
		},

		Some(Value::Array(Items)) => {
			let Patterns:Vec<Value> = Items
				.iter()
				.filter(|Item| {
					Item.as_str()
						.map(|Pattern| !Pattern.is_empty())
						.unwrap_or(false)
				})
				.cloned()
				.collect();

			if Patterns.is_empty() { None } else { Some(Patterns) }
		},

		_ => None,
	}
}

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	mut Arguments:Vec<Value>,
) -> Result<Value, String> {
	use Common::{Search, Search::Trait as _};

	let (QueryValue, mut OptionsValue, ClientID, Offset) =
		if Arguments.first().map(|V| V.is_object()).unwrap_or(false) {
			let Query = Arguments.remove(0);

			let Options = Arguments.first().cloned().unwrap_or(Value::Null);

			let ClientID = Arguments
				.get(1)
				.and_then(Value::as_str)
				.map(str::to_owned);

			let Offset = Arguments.get(2).and_then(Value::as_u64);

			(Query, Options, ClientID, Offset)
		} else {
			match Arguments.first().and_then(|V| V.as_str()).map(str::to_owned)
			{
				Some(Pattern) => {
					let ClientID = Arguments
						.get(8)
						.and_then(Value::as_str)
						.map(str::to_owned);

					let Offset = Arguments.get(9).and_then(Value::as_u64);
					let IsRegex = ArgBool(&Arguments, 1);

					let IsCase = ArgBool(&Arguments, 2);

					let IsWord = ArgBool(&Arguments, 3);

					// Positional wire shape (Wind's Effect SearchService):
					// [pattern, isRegex, isCaseSensitive, isWordMatch, include,
					// exclude, maxResults]. include/exclude accept both a
					// single glob string and a string[].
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
							"pattern": Pattern,
							"isRegExp": IsRegex,
							"isCaseSensitive": IsCase,
							"isWordMatch": IsWord,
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
	let SearchID = RunTime
		.Environment
		.ApplicationState
		.Feature
		.SearchIDCounter
		.fetch_add(1, AtomicOrdering::Relaxed);

	// Register the cooperative cancellation flag and thread the id into
	// the options payload (`__searchID`). The provider's synchronous
	// ripgrep walk polls the flag per entry - the task-level abort below
	// only lands at an await point, which the walk never reaches.
	let CancelFlag = Arc::new(std::sync::atomic::AtomicBool::new(false));

	let CancellationFlags = RunTime
		.Environment
		.ApplicationState
		.Feature
		.SearchCancellationFlags
		.clone();

	let _ = CancellationFlags.insert(SearchID, CancelFlag);

	// Publish the internal id so a `Cancel` envelope naming this request's
	// correlation id can flip the flag the ripgrep walk polls per entry - and
	// abort the task below - instead of waiting for the walk to finish.
	crate::IPC::Cancellation::BindCurrent(
		crate::IPC::Cancellation::Target::Search(SearchID),
	);

	if !OptionsValue.is_object() {
		OptionsValue = json!({});
	}

	match OptionsValue.as_object_mut() {
		Some(Object) => {
			Object.insert("__searchId".to_string(), json!(SearchID));

			match ClientID {
				Some(Client) if !Client.is_empty() => {
					Object.insert("clientId".to_string(), json!(Client));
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

	let ActiveSearches =
		RunTime.Environment.ApplicationState.Feature.ActiveSearches.clone();

	let Handle = tokio::task::spawn(async move {
		Environment.TextSearch(QueryValue, OptionsValue).await
	});

	let AbortHandle = Handle.abort_handle();

	let _ = ActiveSearches.insert(SearchID, AbortHandle);

	let Result = Handle.await;

	// Clean up regardless of outcome.
	ActiveSearches.remove(&SearchID);

	CancellationFlags.remove(&SearchID);

	match Result {
		Ok(Ok(Value)) => Ok(Value),

		Ok(Err(Failure)) => Err(Failure.to_string()),

		// Task was aborted via search:cancel - return empty results.
		Err(JoinError) if JoinError.is_cancelled() => {
			dev_log!("search", "search:textSearch id={} cancelled", SearchID);

			Ok(json!([]))
		},

		Err(JoinError) => Err(JoinError.to_string()),
	}
}
