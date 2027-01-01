//! # LibraryMountain::RunTime::Shutdown::Shutdown: shutdown orchestrator
//!
//! ## Contract
//!
//! - `Shutdown()`: emits `sky://lifecycle/willShutdown` with
//!   `{"reason":"quit","phase":"ShutdownRequested"}` (the existing lifecycle
//!   channel; the ext-host-specific phases ride `sky://exthost/debug-close`
//!   from `ShutdownCocoonWithRetry`), then runs `ShutdownWithRecovery` and logs
//!   the outcome.
//! - `MUST` still run `ShutdownWithRecovery` when the emit fails (mechanism:
//!   `match` logs the emit error and falls through).
//!
//! ## Limits
//!
//! - Does not return or propagate errors: emit and recovery failures are logged
//!   only.
//! - Does not wait for listeners to acknowledge `sky://lifecycle/willShutdown`.

impl ApplicationRunTime {

	/// Emits `sky://lifecycle/willShutdown`, then runs `ShutdownWithRecovery`
	/// and logs the outcome.
	pub async fn Shutdown(&self) {
		dev_log!(
			"lifecycle",

			"[ApplicationRunTime] Initiating graceful shutdown of services..."
		);

		match self.Environment.ApplicationHandle.emit(
			"sky://lifecycle/willShutdown",

			serde_json::json!({
				"phase": "ShutdownRequested",
				"reason": "quit",
			}),
		) {
			Err(Error) => {
				dev_log!(
					"lifecycle",

					"warn: [ApplicationRunTime] sky://lifecycle/willShutdown \
					 emit failed: {}",
					Error
				);
			},

			Ok(_) => {},
		}

		match self.ShutdownWithRecovery().await {
			Ok(()) => {
				dev_log!(
					"lifecycle",

					"[ApplicationRunTime] Service shutdown tasks completed \
					 successfully."
				)
			},

			Err(Error) => {
				dev_log!(
					"lifecycle",

					"error: [ApplicationRunTime] Service shutdown completed \
					 with errors: {}",
					Error
				)
			},
		}
	}
}

use tauri::Emitter;

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
