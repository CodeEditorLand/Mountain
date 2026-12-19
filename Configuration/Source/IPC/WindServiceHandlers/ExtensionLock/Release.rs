//! # Mountain::IPC::WindServiceHandlers::ExtensionLock::Release
//!
//! ## What this is
//!
//! Wire method `extensionLock:release(requestId)`: gives up the lock when the
//! request holds it (handing it to the next queued waiter) or takes the
//! request out of its queue when it is still waiting. Entries with nothing
//! held or queued are dropped from the table.
//!
//! ## What it refuses
//!
//! - A missing or non-string `requestId`: parameter error.
//! - A release for a request that holds nothing: a no-op success (the window
//!   may release a request whose acquire was cancelled).

use serde_json::{Value, json};

use super::Table::{GrantNext, Map};

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let RequestID = Arguments
		.first()
		.and_then(Value::as_str)
		.ok_or_else(|| {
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

	Ok(json!(null))
}
