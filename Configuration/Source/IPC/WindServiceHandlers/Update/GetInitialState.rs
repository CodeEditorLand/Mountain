//! # LibraryMountain::IPC::WindServiceHandlers::Update::GetInitialState: idle state
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: handles wire method
//!   `update:_getInitialState`; logs the call and returns `{ type: "idle",
//!   updateType: 0 }`.
//! - `MUST` return the idle shape; it never reports an available update.
//!
//! ## Limits
//!
//! - Always returns `Ok`; it reads no feed and reports no real update state.

use serde_json::{Value, json};

/// Returns the initial `idle` update state with `updateType: 0`.
pub async fn Fn() -> Result<Value, String> {
	dev_log!("update", "update:_getInitialState");

	Ok(json!({ "type": "idle", "updateType": 0 }))
}
