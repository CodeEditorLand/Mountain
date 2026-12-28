//! # LibraryMountain::Binary::Service::CocoonStart: Cocoon sidecar startup
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>, <Environment>) -> Result<(), String>`:
//!   initialises and starts the Cocoon sidecar via `InitializeCocoon`.
//! - `MUST` return `Ok(())` when `InitializeCocoon` fails: the error is logged
//!   as a warning and the workbench continues in degraded mode (mechanism:
//!   `match` arm returns `Ok(())`).
//!
//! ## Limits
//!
//! - Does not retry a failed start; `ProcessManagement::CocoonManagement` owns
//!   the launch sequence.
//! - Never returns `Err`; the `Result` return type is kept for callers.

/// Starts the Cocoon extension-host sidecar.
///
/// Returns `Ok(())` on both success and failure; a failure is logged as a
/// warning and the workbench continues in degraded mode.
pub async fn Fn(
	ApplicationHandle:&tauri::AppHandle,

	Environment:&std::sync::Arc<MountainEnvironment>,
) -> Result<(), String> {

	match InitializeCocoon(ApplicationHandle, Environment).await {
		Ok(()) => {
			dev_log!(
				"cocoon",

				"[Cocoon] [Start] Cocoon sidecar started successfully."
			);

			Ok(())
		},

		Err(e) => {
			dev_log!(
				"cocoon",

				"warn: [Cocoon] [Start] Cocoon unavailable (degraded mode): {}",

				e
			);

			Ok(()) // Graceful degradation - workbench works without Cocoon
		},
	}
}

use crate::{
	Environment::MountainEnvironment::MountainEnvironment,
	ProcessManagement::CocoonManagement::Lifecycle::InitializeCocoon::Fn as InitializeCocoon,
	dev_log,
};
