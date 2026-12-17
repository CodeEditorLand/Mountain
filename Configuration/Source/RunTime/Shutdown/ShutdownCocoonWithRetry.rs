//! # Mountain::RunTime::Shutdown::ShutdownCocoonWithRetry
//!
//! ## What this is
//!
//! Sends `$shutdown` over gRPC to Cocoon (3 attempts, 500 ms settle on success,
//! 1 s between retries), marks the Vine client shutting down, then hard-kills
//! the child regardless so a gRPC failure never orphans it on port 50052.
//!
//! ## What it refuses
//!
//! - All attempts failing: the last `Common::Enum` error (or `Unknown` naming
//!   the exhausted retries); the hard-kill still runs.

use std::sync::Arc;

use CommonLibrary::{
	Environment::Requires::Trait as _,
	Error::Common,
	IPC,
	IPC::Provider::Trait as _,
};

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

impl ApplicationRunTime {
	/// Shutdowns cocoon with retry.
	pub async fn ShutdownCocoonWithRetry(&self) -> Result<(), Common::Enum> {
		let IPCProvider:Arc<dyn IPC::Provider::Trait> =
			self.Environment.Require();

		let MaximumAttempts = 3;

		let mut Attempts = 0;

		let mut GracefulOk = false;

		let mut LastError:Option<Common::Enum> = None;

		while Attempts < MaximumAttempts {
			match IPCProvider
				.SendNotificationToSideCar(
					"cocoon-main".to_string(),
					"$shutdown".to_string(),
					serde_json::Value::Null,
				)
				.await
			{
				Ok(()) => {
					tokio::time::sleep(tokio::time::Duration::from_millis(500))
						.await;

					GracefulOk = true;

					break;
				},

				Err(Error) => {
					Attempts += 1;

					LastError = Some(Error.clone());

					if Attempts < MaximumAttempts {
						dev_log!(
							"lifecycle",
							"warn: [ApplicationRunTime] Cocoon shutdown \
							 attempt {} failed: {}. Retrying...",
							Attempts,
							Error
						);

						tokio::time::sleep(tokio::time::Duration::from_millis(
							1000,
						))
						.await;
					}
				},
			}
		}

		// Mark the Vine gRPC client shutting down BEFORE the SIGKILL so any
		// background tokio task firing `SendNotification` after this flips
		// short-circuits to `Ok(())` instead of attempting a TCP connect to
		// the dead socket and logging a false-positive `Connection refused`.
		::Vine::Client::MarkShutdown::Fn();

		// Atom I6: always reap the child after the graceful attempt. No-op if
		// the child already exited from $shutdown.
		crate::ProcessManagement::CocoonManagement::HardKillCocoon().await;

		if GracefulOk {
			Ok(())
		} else {
			Err(LastError.unwrap_or_else(|| {
				Common::Enum::Unknown {
					Description:"Failed to shutdown Cocoon after maximum \
					             retries"
						.to_string(),
				}
			}))
		}
	}
}
