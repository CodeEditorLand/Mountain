//! # LibraryMountain::RunTime::Shutdown::ShutdownWithRecovery: recoverable shutdown
//!
//! ## Contract
//!
//! - `ShutdownWithRecovery() -> Result<(), Error_Common::Enum>`: runs Cocoon
//!   shutdown, terminal disposal, state save and pending-operation flush in
//!   that order.
//! - `MUST` run every step even when an earlier step fails (mechanism: each
//!   `match` records the error and continues).
//! - Refuses any sub-step failure with `Error_Common::Enum::Unknown` naming the
//!   error count and list (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not collect the flush outcome: `FlushPendingOperations` returns no
//!   error.

impl ApplicationRunTime {

	/// Runs every shutdown step, collecting errors into one summary.
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::Unknown` naming the count and list of
	/// steps that failed.
	pub async fn ShutdownWithRecovery(&self) -> Result<(), Error_Common::ErrorCommon> {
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
			Err(Error_Common::ErrorCommon::Unknown {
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

use Common::Error::Common as Error_Common;

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
