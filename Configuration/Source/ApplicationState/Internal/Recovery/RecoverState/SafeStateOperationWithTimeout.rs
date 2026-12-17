//! # Mountain::ApplicationState::Internal::Recovery::RecoverState::SafeStateOperationWithTimeout
//!
//! ## What this is
//!
//! Runs a synchronous, blocking state operation off-thread with a hard timeout
//! (`recv_timeout`); the thread may finish in the background after the timeout
//! fires, only the receiver gives up. Used during recovery so a hung repair
//! cannot stall the main runtime.
//!
//! ## What it refuses
//!
//! - Operations exceeding `TimeoutMs`: logged and refused with
//!   `Common::Enum::Unknown` naming the operation.

use CommonLibrary::Error::Common;

use crate::dev_log;

/// Public entry point for this module.
pub fn Fn<T, F>(
	Operation:F,

	TimeoutMs:u64,

	OperationName:&str,
) -> Result<T, Common::Enum>
where
	F: FnOnce() -> Result<T, Common::Enum> + Send + 'static,
	T: Send + 'static, {
	let (Sender, Receiver) = std::sync::mpsc::channel();

	std::thread::spawn(move || {
		let _ = Sender.send(Operation());
	});

	match Receiver.recv_timeout(std::time::Duration::from_millis(TimeoutMs)) {
		Ok(Result) => Result,

		Err(_) => {
			dev_log!(
				"lifecycle",
				"error: [RecoverState] Operation '{}' timed out after {}ms",
				OperationName,
				TimeoutMs
			);

			Err(Common::Enum::Unknown {
				Description:format!("Operation '{}' timed out", OperationName),
			})
		},
	}
}
