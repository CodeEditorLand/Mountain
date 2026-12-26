//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Power::StartPowerSaveBlocker: allocates an id
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: increments the function-local
//!   `NextBlockerID` counter and returns the new id as a JSON number.
//! - `MUST` answer `Ok` always (mechanism: no fallible branch).
//!
//! ## Limits
//!
//! - Does not start any power-save blocker or spawn a child process; the id is
//!   not registered with `PowerSaveBlocker`.
//! - The counter is process-local and resets on restart.

/// Returns a fresh blocker id without starting a blocker.
///
/// Always returns `Ok`.
pub fn Fn() -> Result<Value, String> {

	static NextBlockerID:AtomicU64 = AtomicU64::new(1);

	Ok(json!(NextBlockerID.fetch_add(1, Ordering::Relaxed)))
}

use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};
