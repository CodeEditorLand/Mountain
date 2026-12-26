//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Power::StartPowerSaveBlocker: starts a blocker
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: delegates to
//!   `PowerSaveBlocker::Start::Fn()`, so the same backend table is used as the
//!   `nativeHost:startPowerSaveBlocker` route: macOS spawns `caffeinate`,
//!   Windows starts a `SetThreadExecutionState` thread, and both return the
//!   registered blocker id.
//! - Refuses a backend start failure with the delegate's `Err` text.
//!
//! ## Limits
//!
//! - Hosts other than macOS and Windows answer `null` and register nothing.
//! - Blocker ids are process-local and reset on restart.

/// Starts a power-save blocker and returns its registered id.
///
/// # Errors
///
/// Returns the delegate's error when the platform backend cannot start.
pub fn Fn() -> Result<Value, String> { super::PowerSaveBlocker::Start::Fn() }

use serde_json::Value;
