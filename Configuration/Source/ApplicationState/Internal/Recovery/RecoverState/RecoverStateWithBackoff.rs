//! # Mountain::ApplicationState::Internal::Recovery::RecoverState::RecoverStateWithBackoff: retry with exponential backoff
//!
//! ## Contract
//!
//! - `Fn(<Operation>, <MaxAttempts>, <OperationName>) ->
//!   Result<T, Common::Enum>`: calls `<Operation>` up to `<MaxAttempts>` times,
//!   sleeping 100 ms before
//!   the second attempt and doubling the delay after each retry.
//! - Refuses exhausted attempts with the last error verbatim (mechanism:
//!   `Result`).
//! - Refuses zero attempts with `Common::Enum::Unknown` naming the operation
//!   and count (mechanism: loop exit `Result`).
//!
//! ## Limits
//!
//! - Does not cap the delay; it doubles until the last attempt.
//! - `<Operation>` is synchronous and runs on the calling task; only the sleep
//!   yields.

use Common::Error::Common;

use crate::dev_log;

/// Retries `<Operation>` up to `<MaxAttempts>` times with doubling 100 ms
/// delays.
///
/// # Errors
///
/// Returns the last error from `<Operation>` when every attempt fails, or
/// `Common::Enum::Unknown` when `<MaxAttempts>` is zero.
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
