//! # Mountain::IPC::WindServiceHandlers::ExtensionHost::StarterCreate: `extensionHostStarter:createExtensionHost` handler
//!
//! ## Contract
//!
//! - `Fn(_Arguments) -> Result<Value, String>`: allocates the next
//!   extension-host id from a process-wide counter and answers `{ "id": "<id>"
//!   }` as a string.
//! - `MUST` return a fresh monotonically increasing id on every call.
//!
//! ## Limits
//!
//! - Does not spawn an extension host; spawning happens in `InitializeCocoon`.
//! - Never returns `Err` and ignores `_Arguments`.

use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

/// Monotonic next extension-host id.
static NEXT_HOST_ID:AtomicU64 = AtomicU64::new(1);

/// Allocates and returns the next extension-host id.
pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {
	let ID = NEXT_HOST_ID.fetch_add(1, Ordering::Relaxed);

	Ok(json!({ "id": ID.to_string() }))
}
