//! # LibraryMountain::Binary::Shutdown::RuntimeShutdown: shuts down the `ApplicationRunTime` and its services
//!
//! ## Contract
//!
//! - `RuntimeShutdown(<ApplicationHandle>) -> Result<(), String>`: resolves the
//!   managed `Arc<ApplicationRunTime>` from Tauri state and awaits
//!   `RunTime.Shutdown()`, which emits `sky://lifecycle/willShutdown` and runs
//!   `ShutdownWithRecovery`.
//! - `MUST` return `Ok(())` once `Shutdown` completes: sub-step errors are
//!   logged by the runtime, not returned (mechanism: `Shutdown` returns `()`).
//!
//! ## Limits
//!
//! - Panics when no `Arc<ApplicationRunTime>` was managed into Tauri state
//!   (`state::<Arc<ApplicationRunTime>>`).
//! - Never returns `Err`; the `Result` return type is kept for callers.

/// Shuts down the `ApplicationRunTime` and its services.
///
/// Awaits `ApplicationRunTime::Shutdown`, which emits
/// `sky://lifecycle/willShutdown` and runs `ShutdownWithRecovery`.
///
/// # Panics
///
/// Panics when no `Arc<ApplicationRunTime>` was managed into Tauri state.
pub async fn RuntimeShutdown(
	ApplicationHandle: &tauri::AppHandle,
) -> Result<(), String> {
	dev_log!(
		"lifecycle",
		"[Shutdown] [Runtime] Shutting down ApplicationRunTime..."
	);

	ApplicationHandle
		.state::<Arc<ApplicationRunTime>>()
		.inner()
		.clone()
		.Shutdown()
		.await;

	dev_log!("lifecycle", "[Shutdown] [Runtime] ApplicationRunTime stopped.");

	Ok(())
}

use std::sync::Arc;

use tauri::Manager;

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
