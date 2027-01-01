//! # LibraryMountain::ApplicationState::Internal::Recovery::RecoverState::SafeStateOperationWithTimeout: off-thread operation with a hard timeout
//!
//! ## Contract
//!
//! - `Fn(<Operation>, <TimeoutMs>, <OperationName>) -> Result<T,
//!   Error_Common::Enum>`: runs `<Operation>` on a spawned thread and waits at
//!   most `<TimeoutMs>`.
//! - Refuses a timeout with `Error_Common::Enum::Unknown` naming
//!   `<OperationName>` (mechanism: `recv_timeout` mapped through
//!   `M!`/`Take_Ok_Or`).
//!
//! ## Limits
//!
//! - Does not stop the spawned thread; it may keep running after the timeout.
//! - A panicked operation thread drops the sender and is reported as a timeout.

/// Runs `<Operation>` on a spawned thread and returns its result, or an error
/// after `<TimeoutMs>`.
///
/// # Errors
///
/// Returns the operation's own error unchanged, or
/// `Error_Common::Enum::Unknown` when the timeout expires or the worker thread
/// drops the sender.
pub fn Fn<T, F>(
	Operation:F,

	TimeoutMs:u64,

	OperationName:&str,
) -> Result<T, Error_Common::ErrorCommon>
where
	F: FnOnce() -> Result<T, Error_Common::ErrorCommon> + Send + 'static,

	T: Send + 'static, {

	let (Sender, Receiver) = std::sync::mpsc::channel();

	Hosted::Execution::Spawn::Thread("land-thread", 0, move || {
		let _ = Sender.send(Operation());
	}).expect("Hosted thread spawn");

	M!(Take_Ok_Or(
		Receiver.recv_timeout(std::time::Duration::from_millis(TimeoutMs)),

		Result,

		_,

		{
			dev_log!(
				"lifecycle",

				"error: [RecoverState] Operation '{}' timed out after {}ms",

				OperationName,

				TimeoutMs
			);

			Err(Error_Common::ErrorCommon::Unknown {
				Description:format!("Operation '{}' timed out", OperationName),
			})
		}
	))
}

use Common::Error::Common as Error_Common;

use crate::dev_log;
