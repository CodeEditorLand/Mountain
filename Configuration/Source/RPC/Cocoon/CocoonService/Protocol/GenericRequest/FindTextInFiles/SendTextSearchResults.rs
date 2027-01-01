//! # FindTextInFiles::SendTextSearchResults: send the per-file `$handleTextSearchResult` notifications
//!
//! - `Fn(&Matches, <SearchRequestID>)`: builds the raw `IFileMatch` rows with
//!   `TextSearchResultOf::Fn` and sends one `ExtHostWorkspace` notification per
//!   file with the `$handleTextSearchResult` wire key and the payload
//!   `{ requestId: <SearchRequestID>, result: <IFileMatch> }`; the ext host
//!   resolves the mounted `MainThreadWorkspaceShape.$startTextSearch` session
//!   by `requestId` and revives `result.resource`/`results`.
//! - Under `ReactorBestEffort` the sends go through the shared bounded
//!   `ReactorNotify::Notify` proactor; otherwise each send awaits the direct
//!   Vine notification and a failure is logged.
//! - `MUST NOT` fail the caller: a missing/corrupt match list yields no
//!   notifications and a send failure is logged only (mechanism: `Vec` +
//!   `Err` log).
//!
//! ## Limits
//!
//! - Sends are sequential; a large result set sends one notification per file
//!   rather than batching them into the `$handleTextSearchResult` per-file
//!   shape.

/// Sends the raw per-file `$handleTextSearchResult` notifications best-effort.
pub(super) async fn Fn(Matches:&Value, SearchRequestID:u64) {

	for File in super::TextSearchResultOf::Fn(Matches) {
		let Payload = json!({
			"requestId": SearchRequestID,
			"result": File,
		});

		#[cfg(feature = "ReactorBestEffort")]
		crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
			"cocoon-main",

			"$handleTextSearchResult",

			Payload,
		);

		#[cfg(not(feature = "ReactorBestEffort"))]
		match Vine::Client::Dispatch::SendNotification::Fn(
			"cocoon-main".to_string(),

			"$handleTextSearchResult".to_string(),

			Payload,
		)
		.await
		{
			Ok(()) => {},

			Err(Error) => {
				crate::dev_log!(
					"search",

					"warn: [FindTextInFiles] $handleTextSearchResult failed: {:?}",

					Error
				);
			},
		}
	}
}

use serde_json::{Value, json};
