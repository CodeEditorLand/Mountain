//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileUnwatch: unregisters a filesystem watcher by token
//!
//! ## Contract
//!
//! - `Fn(RunTime, Arguments) -> Result<Value, String>`: unregisters the watcher
//!   token `Arguments[0]` (string or number) via `UnregisterWatcher` and
//!   returns `null`.
//! - `MUST` also accept VS Code's `DiskFileSystemProviderClient.unwatch` shape
//!   `[sessionId, requestId]`: the token becomes the session-scoped handle
//!   `<sessionId>:<requestId>` registered by `FileWatch`.
//! - `MUST NOT` fail on an empty or missing token: returns `Ok(null)`
//!   (mechanism: `if Token.is_empty()` early return).
//! - Refuses unregister failures as `"file:unwatch: <error>"` (mechanism:
//!   `map_err` on `Result`).
//!
//! ## Limits
//!
//! - Does not verify that the token belonged to a live watcher; the environment
//!   owns that check.

/// Unregisters a filesystem watcher by token.
///
/// # Errors
///
/// Returns `Err(String)` when the environment refuses the unregister; an
/// empty or missing token returns `null` instead.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	// VS Code's `DiskFileSystemProviderClient.unwatch` sends
	// `[sessionId, requestId]`; `FileWatch` derives the same session-scoped
	// handle `<sessionId>:<requestId>`. A single argument is already a handle.
	let Token = match (Arguments.get(0), Arguments.get(1)) {
		(Some(Session), Some(RequestID))
			if Session.is_string()
				&& (RequestID.is_string() || RequestID.is_number()) =>
		{
			format!(
				"{}:{}",
				Session.as_str().unwrap_or_default(),
				RequestID
					.as_str()
					.map(str::to_string)
					.or_else(|| RequestID.as_u64().map(|N| N.to_string()))
					.unwrap_or_default()
			)
		},

		_ => {
			M!(Arguments
				.first()
				.and_then(|V| {
					// Handle both numeric and string tokens.
					V.as_str()
						.map(str::to_owned)
						.or_else(|| V.as_u64().map(|N| N.to_string()))
				})
				|> Default)
		},
	};

	if Token.is_empty() {
		return Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::DiscardReasonRow::New(
				"FileSystem:FileUnwatch",
			),
		);
	}

	dev_log!("filewatcher", "file:unwatch handle={}", Token);

	M!((RunTime
		.Environment
		.UnregisterWatcher(Token)
		.await) |> Context("file:unwatch"))?;

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"FileSystem:FileUnwatch",
		),
	)
}

use std::sync::Arc;

use Common::FileSystem::{Watcher, Watcher::ContractWatcher as _};
use serde_json::Value;

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
