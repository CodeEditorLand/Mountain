//! # Mountain::ApplicationState::Internal::Recovery::RecoverState::RecoverStateWithBackoff
//!
//! ## What this is
//!
//! Retries a recovery `Operation` up to `MaxAttempts` times with exponential
//! backoff (100 ms doubled per failure), yielding the runtime during each
//! sleep.
//!
//! ## What it refuses
//!
//! - Exhausted attempts: the last error verbatim; zero attempts: `Unknown`
//!   naming the operation and count.

use CommonLibrary::Error::Common;

use crate::dev_log;

/// Public entry point for this module.
pub async fn Fn<F, T>(
	Operation:F,

	MaxAttempts:u32,

	OperationName:&str,
) -> Result<T, Common::Enum>
where
	F: Fn() -> Result<T, Common::Enum> + Send, {
	let mut Attempt = 0;

	let mut DelayMs:u64 = 100;

	while Attempt < MaxAttempts {
		match Operation() {
			Ok(Result) => return Ok(Result),

			Err(Error) => {
				Attempt += 1;

				if Attempt == MaxAttempts {
					return Err(Error);
				}

				dev_log!(
					"lifecycle",
					"warn: [RecoverState] Attempt {} failed for '{}': {}. \
					 Retrying in {}ms...",
					Attempt,
					OperationName,
					Error,
					DelayMs
				);

				tokio::time::sleep(tokio::time::Duration::from_millis(DelayMs))
					.await;

				DelayMs *= 2;
			},
		}
	}

	Err(Common::Enum::Unknown {
		Description:format!(
			"Failed to recover state for '{}' after {} attempts",
			OperationName, MaxAttempts
		),
	})
}
