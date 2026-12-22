//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionLock::Release: `extensionLock:release` handler
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Result<Value, String>`: removes the request id from
//!   every queue; when it holds a lock, clears the holder and hands the lock to
//!   the next waiter; answers `null`.
//! - `MUST` accept both `[requestId]` and the desktop main-process proxy shape
//!   `[windowId, requestId]` (mechanism: `Request_ID`).
//! - `MUST` drop table entries with no holder and no waiters.
//! - Refuses a missing or non-string `requestId` with a parameter error
//!   (mechanism: `Result` via `ok_or_else`); a release for an unknown or
//!   non-holding request is a no-op success.
//!
//! ## Limits
//!
//! - Does not verify that the request ever acquired a lock.
//! - Scans every extension entry on each release.

use serde_json::{Value, json};

use super::Table::{GrantNext, Map};

/// Reads `requestId` from either `[requestId]` or `[windowId, requestId]`.
fn Request_ID(Arguments:&[Value]) -> Option<&str> {
	// A two-or-more-argument call is the proxy shape, even when its window id
	// is a string label such as `"main"`.
	if Arguments.len() >= 2 {
		return Arguments.get(1).and_then(Value::as_str);
	}

	Arguments.first().and_then(Value::as_str)
}

/// Releases the lock or queue slot held by `Arguments[0]`.
///
/// # Errors
///
/// Returns a parameter error when `requestId` is missing or not a string.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let RequestID = Request_ID(&Arguments).ok_or_else(|| {
		"extensionLock:release requires a requestId string".to_string()
	})?;

	let mut Table = Map().lock();

	for State in Table.values_mut() {
		State.Waiters.retain(|Each| Each.RequestID != RequestID);

		if State.Held.as_deref() == Some(RequestID) {
			State.Held = None;

			State.HeldWindow = None;

			GrantNext(State);
		}
	}

	Table.retain(|_, State| State.Held.is_some() || !State.Waiters.is_empty());

	Store::Discard::Ack(Store::Discard::Reason::New("ExtensionLock:Release"))
}
