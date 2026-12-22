//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionLock::Release: `extensionLock:release` handler
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Result<Value, String>`: removes `Arguments[0]` from
//!   every queue; when it holds a lock, clears the holder and hands the lock to
//!   the next waiter; answers `null`.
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

/// Releases the lock or queue slot held by `Arguments[0]`.
///
/// # Errors
///
/// Returns a parameter error when `requestId` is missing or not a string.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let RequestID =
		Arguments.first().and_then(Value::as_str).ok_or_else(|| {
			"extensionLock:release requires a requestId string".to_string()
		})?;

	let mut Table = Map().lock();

	for State in Table.values_mut() {
		State.Waiters.retain(|Each| Each.RequestID != RequestID);

		if State.Held.as_deref() == Some(RequestID) {
			State.Held = None;

			GrantNext(State);
		}
	}

	Table.retain(|_, State| State.Held.is_some() || !State.Waiters.is_empty());

	Store::Discard::Ack(Store::Discard::Reason::New("ExtensionLock:Release"))
}
