//! # LibraryMountain::RPC::Cocoon::CocoonService::Protocol::GenericRequest::FindTextInFiles: workspace text-search wire
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   serves the `findTextInFiles` generic request that Cocoon's Relay uses for
//!   `MainThreadWorkspaceShape.$startTextSearch` (and the legacy
//!   `$findTextInFiles` alias). It reads the query from the object `pattern`
//!   (an `IPatternInfo` object) or a bare pattern string plus optional
//!   `isCaseSensitive`/`isRegExp`/`isWordMatch` flags, the `options` object,
//!   the optional `folder` and the optional `requestId`, and calls
//!   `Search::WorkbenchSearch::TextSearch`.
//! - When `requestId` is present the handler is the Mountain sender for
//!   `ExtHostWorkspace$handleTextSearchResult`: it streams one `{ requestId,
//!   result: { resource, results } }` notification per matched file
//!   (`TextSearchResultOf`, `SendTextSearchResults`) through the Cocoon reverse
//!   route and replies the `ITextSearchComplete` shape `{ "limitHit": false }`.
//! - Without `requestId` it keeps the generic `{ "matches": <FileMatch[]> }`
//!   reply so non-`$startTextSearch` callers are unchanged.
//! - `TextSearchOptionsOf::Fn(&Params) -> Value` normalizes the
//!   `ITextQueryBuilderOptions` fields into Mountain's `TextSearchOptions`
//!   (`includePattern` -> `include`, `excludePattern` -> `exclude`,
//!   `ignoreSymlinks` -> `followSymlinks`, `disregard*IgnoreFiles` ->
//!   `use*IgnoreFiles`, `maxResults`, `surroundingContext` ->
//!   `beforeContext`/`afterContext`) and sets `folders` from the `folder` URI
//!   components so one explicit folder searches that root.
//! - `TextSearchResultOf::Fn(&Matches) -> Vec<Value>` converts each `FileMatch`
//!   (`resource`, `matches[]` with `preview`, 1-based `lineNumber`, 0-based
//!   `columns`, context lines) into the vanilla raw `IFileMatch` shape expected
//!   by `$handleTextSearchResult`: a `URIComponents` `resource` and `results`
//!   of `ITextSearchMatch` (`previewText`, `rangeLocations` with 1-based
//!   source/preview positions) plus `ITextSearchContext` rows for before/after
//!   context.
//! - Refuses a query/provider failure with a `-32000` error frame carrying
//!   `findTextInFiles: <error>` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The ext-host `CancellationToken` is not carried over the Relay JSON
//!   boundary; a generic request runs to completion (the explicit route has no
//!   `CancelOperation` race, unlike the Track passthrough).
//! - Preview options are not re-applied: each match sends the Mountain preview
//!   line (`preview`, capped at 512 bytes by the provider) as `previewText`;
//!   multi-line ranges, captures and `webviewIndex`/`cellFragment` are not
//!   emitted.
//! - `surroundingContext` maps to both before and after context; a query that
//!   carries `beforeContext`/`afterContext` directly is not remapped
//!   (`ITextQueryBuilderOptions` is the upstream MainThread shape).
//! - Reply `limitHit` is always `false`: `TextSearch` applies `maxResults` but
//!   does not report truncation.
//! - `$handleTextSearchResult` notifications are best-effort: under
//!   `ReactorBestEffort` they go through the bounded notification proactor and
//!   a failed direct send is logged, never rolled back into the reply.
//!
//! Because: `MainThreadWorkspaceShape.$startTextSearch` is the only upstream
//! caller of `$handleTextSearchResult`, and its Relay wire is
//! `findTextInFiles`.

/// Normalizes the search request options and folder root.
mod TextSearchOptionsOf;

/// Builds the raw `IFileMatch` rows for `$handleTextSearchResult`.
mod TextSearchResultOf;

/// Sends the per-file `$handleTextSearchResult` notifications.
mod SendTextSearchResults;

#[cfg(test)]
mod Test;

/// Runs the text search and answers the generic request.
///
/// # Errors
///
/// Never returns `Err(Status)`; a provider failure answers a `-32000` error
/// frame through `FileSystem::Err::Fn`.
pub async fn Fn(
	RequestID: u64,

	Params: Value,

	Environment: &MountainEnvironment,
) -> Response<GenericResponse> {
	let RawPattern = Params
		.get("pattern")
		.or_else(|| Params.get("query"))
		.or_else(|| Params.get(0))
		.cloned()
		.unwrap_or(Value::Null);

	let Query = match RawPattern {
		Value::Object(_) => RawPattern,

		Value::String(Text) => {
			json!({
				"isCaseSensitive": Params
					.get("isCaseSensitive")
					.and_then(Value::as_bool)
					.unwrap_or(false),

				"isRegExp": Params
					.get("isRegExp")
					.and_then(Value::as_bool)
					.unwrap_or(false),

				"isWordMatch": Params
					.get("isWordMatch")
					.and_then(Value::as_bool)
					.unwrap_or(false),

				"pattern": Text,
			})
		},

		_ => Params.clone(),
	};

	let Options = TextSearchOptionsOf::Fn(&Params);

	let SearchRequestID = Params
		.get("requestId")
		.or_else(|| Params.get(3))
		.and_then(Value::as_u64);

	match Environment.TextSearch(Query, Options).await {
		Ok(Page) => {
			match SearchRequestID {
				Some(SearchRequestID) => {
					SendTextSearchResults::Fn(&Page, SearchRequestID).await;

					// `TextSearch` emits the limit state: a timeout reports
					// `limitHit: true` with its message.
					super::FileSystem::Ok::Fn(
						RequestID,
						&json!({ "limitHit": Page.get("limitHit").and_then(Value::as_bool).unwrap_or(false) }),
					)
				},

				None => {
					// `TextSearch` answers the engine-emitted page
					// `{ files, limitHit, messages }`; the generic reply keeps
					// the historical `{ matches: <FileMatch[]> }` shape over
					// that page.
					super::FileSystem::Ok::Fn(
						RequestID,
						&json!({ "matches": Page.get("files").cloned().unwrap_or(Value::Null) }),
					)
				},
			}
		},

		Err(Error) => {
			super::FileSystem::Err::Fn(
				RequestID,
				-32000,
				format!("findTextInFiles: {}", Error),
			)
		},
	}
}

use serde_json::{Value, json};
use tonic::Response;
use Vine::Generated::GenericResponse;
use Common::{Search, Search::WorkbenchSearch as _};

use crate::Environment::MountainEnvironment::MountainEnvironment;
