//! # LibraryMountain::RunTime::Shutdown::ShutdownCocoonWithRetry: Cocoon shutdown
//!
//! ## Contract
//!
//! - `ShutdownCocoonWithRetry() -> Result<(), Error_Common::Enum>`: sends
//!   `$shutdown` to sidecar `cocoon-main` over the IPC provider up to 3
//!   attempts, waiting 500 ms after a successful send and 1 s between failed
//!   attempts.
//! - `MUST` mark the Vine client shutting down and hard-kill the Cocoon child
//!   after the attempts, even when the graceful notification fails (mechanism:
//!   `Vine::Client::MarkShutdown::Fn` and `CocoonManagement::HardKillCocoon`
//!   run before the return).
//! - Refuses an exhausted graceful shutdown with the last `Error_Common::Enum`
//!   error (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not guarantee Cocoon exits from `$shutdown`: the hard-kill always
//!   runs.
//! - Does not guarantee the `Unknown` fallback error is returned: the loop
//!   always runs at least once, so `LastError` is `Some` on failure.

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::Provider::Trait as _,
};

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

impl ApplicationRunTime {

	/// Sends `$shutdown` to Cocoon with up to 3 attempts, marks the Vine client
	/// shutting down, hard-kills the child, and reports the graceful outcome.
	///
	/// # Errors
	///
	/// Returns the last IPC error when no attempt succeeds.
	pub async fn ShutdownCocoonWithRetry(
		&self,
	) -> Result<(), Error_Common::Enum> {
		let IPCProvider:Arc<dyn IPC::Provider::Trait> =
			self.Environment.Require();

		let MaximumAttempts = 3;

		let mut Attempts = 0;

		let mut GracefulOk = false;

		let mut LastError:Option<Error_Common::Enum> = None;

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
		Vine::Client::MarkShutdown::Fn();

		// Always reap the child after the graceful attempt; no-op if the child
		// already exited from $shutdown.
		crate::ProcessManagement::CocoonManagement::HardKillCocoon().await;

		if GracefulOk {
			Ok(())
		} else {
			Err(LastError.unwrap_or_else(|| {
				Error_Common::Enum::Unknown {
					Description:"Failed to shutdown Cocoon after maximum \
					             retries"
						.to_string(),
				}
			}))
		}
	}
}
