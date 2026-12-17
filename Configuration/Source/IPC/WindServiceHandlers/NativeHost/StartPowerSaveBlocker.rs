//! # Mountain::IPC::WindServiceHandlers::NativeHost::StartPowerSaveBlocker
//!
//! ## What this is
//!
//! Wire method `nativeHost:startPowerSaveBlocker`: allocates a monotonically
//! incrementing blocker ID; the blocker is tracked entirely on the front-end
//! and Mountain returns the ID.
//!
//! ## What it refuses
//!
//! - Actual power-save blocking: only allocates an ID.

use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

pub fn Fn() -> Result<Value, String> {
	static NextBlockerID:AtomicU64 = AtomicU64::new(1);

	let ID = NextBlockerID.fetch_add(1, Ordering::Relaxed);

	Ok(json!(ID))
}
