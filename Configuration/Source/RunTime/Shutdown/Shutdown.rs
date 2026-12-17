//! # Mountain::RunTime::Shutdown::Shutdown
//!
//! ## What this is
//!
//! Top-level shutdown orchestrator: emits `sky://lifecycle/willShutdown` so
//! Wind/Sky can flush dirty editors and dispose sockets, then runs
//! `ShutdownWithRecovery` and logs the outcome.
//!
//! ## What it refuses
//!
//! - Nothing at this level: emission and recovery failures are logged only.

use tauri::Emitter;

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

impl ApplicationRunTime {
	/// shutdown.
	pub async fn Shutdown(&self) {
		dev_log!(
			"lifecycle",
			"[ApplicationRunTime] Initiating graceful shutdown of services..."
		);

		match self.Environment.ApplicationHandle.emit(
			"sky://lifecycle/willShutdown",
			serde_json::json!({ "reason": "quit" }),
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
