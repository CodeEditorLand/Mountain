//! # Mountain::RunTime::Shutdown::ShutdownWithRecovery
//!
//! ## What this is
//!
//! Robust shutdown that continues across individual service failures: Cocoon
//! retry → terminal disposal → state save → flush, collecting errors into one
//! summary.
//!
//! ## What it refuses
//!
//! - Any sub-step failure: aggregated into `Common::Enum::Unknown` naming the
//!   count and list; all steps still run.

use CommonLibrary::Error::Common;

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

impl ApplicationRunTime {
	/// Shutdowns with recovery.
	pub async fn ShutdownWithRecovery(&self) -> Result<(), Common::Enum> {
		dev_log!(
			"lifecycle",
			"[ApplicationRunTime] Initiating robust shutdown with recovery..."
		);

		let mut ShutdownErrors:Vec<String> = Vec::new();

		match self.ShutdownCocoonWithRetry().await {
			Ok(()) => {
				dev_log!(
					"lifecycle",
					"[ApplicationRunTime] Cocoon shutdown successful"
				)
			},

			Err(Error) => {
				ShutdownErrors
					.push(format!("Cocoon shutdown failed: {}", Error));

				dev_log!(
					"lifecycle",
					"warn: [ApplicationRunTime] Cocoon shutdown failed, \
					 continuing..."
				);
			},
		}

		match self.DisposeTerminalsSafely().await {
			Ok(()) => {
				dev_log!(
					"lifecycle",
					"[ApplicationRunTime] Terminal disposal successful"
				)
			},

			Err(Error) => {
				ShutdownErrors
					.push(format!("Terminal disposal failed: {}", Error));

				dev_log!(
					"lifecycle",
					"warn: [ApplicationRunTime] Terminal disposal failed, \
					 continuing..."
				);
			},
		}

		match self.SaveApplicationState().await {
			Ok(()) => {
				dev_log!(
					"lifecycle",
					"[ApplicationRunTime] Application state saved"
				)
			},

			Err(Error) => {
				ShutdownErrors.push(format!("State save failed: {}", Error));

				dev_log!(
					"lifecycle",
					"warn: [ApplicationRunTime] Failed to save application \
					 state, continuing..."
				);
			},
		}

		self.FlushPendingOperations().await;

		if !ShutdownErrors.is_empty() {
			Err(Common::Enum::Unknown {
				Description:format!(
					"Shutdown completed with {} errors: {:?}",
					ShutdownErrors.len(),
					ShutdownErrors
				),
			})
		} else {
			Ok(())
		}
	}
}
