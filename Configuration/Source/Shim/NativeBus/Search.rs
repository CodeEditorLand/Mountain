//! # LibraryMountain::Shim::NativeBus::Search: search handler
//!
//! ## Contract
//!
//! - `Fn(params) -> Result<Value, String>`: acknowledges a search request with
//!   an empty result set.
//!
//! ## Limits
//!
//! - Never returns `Err`; the signature matches the other handlers.

/// Acknowledges a search request with an empty result set.
///
/// # Errors
///
/// Never returns `Err`; the signature matches the other handlers.
pub(super) async fn Fn(params: &Value) -> Result<Value, String> {
	// Search operations are not handled here; this returns an empty result
	// set.
	let _ = params; // Parameters are accepted but not read.

	dev_log!("nativebus", "search: ack (empty results)");

	Ok(json!({
		"matches": 0,
		"results": [],
	}))
}

use serde_json::{Value, json};

use crate::dev_log;
