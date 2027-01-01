//! # LibraryMountain::IPC::ReactorObservation::Failure: bounded failure detail
//!
//! ## Contract
//!
//! - `Failure` holds the failed command, a static reason label and the byte
//!   length of the error string. It never holds the error text or arguments.
//!
//! ## Limits
//!
//! - Metadata only; the raw error is returned to the caller unchanged and is
//!   not retained here.

/// One failed native invocation, retained without raw error text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
	/// IPC command that failed.
	pub command: String,

	/// Static reason label (`NativeIPCFailed`).
	pub reason: &'static str,

	/// Byte length of the error string, never its contents.
	pub error_bytes: usize,
}

impl Failure {
	/// Build a failure record from a command, static reason and error length.
	pub fn New(
		command: String,

		reason: &'static str,

		error_bytes: usize,
	) -> Self {
		Self { command, reason, error_bytes }
	}
}
