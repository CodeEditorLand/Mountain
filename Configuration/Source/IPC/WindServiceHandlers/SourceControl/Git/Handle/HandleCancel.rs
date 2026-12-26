//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Handle::HandleCancel: cancel a running git operation
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Result<Value, String>`: handles wire method
//!   `git:cancel(operationID)`; takes the PID registered for `<OperationID>`
//!   and sends SIGTERM (Unix) or `taskkill /PID <pid> /T /F` (Windows), then
//!   returns `null`.
//! - Refuses an unknown or empty id by logging and returning `null` instead of
//!   an error (mechanism: `match` on `Option`).
//!
//! ## Limits
//!
//! - Kill-command failures are ignored; the handler does not wait for or
//!   confirm process exit.
//! - A PID is consumed on cancel, so a second cancel for the same id is a
//!   no-op.

/// Cancels the git operation named by `<Arguments>[0]`.
///
/// # Errors
///
/// Never returns `Err`; an unknown operation id is a logged no-op.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let OperationID = M!(Arguments
		.get(0)
		.and_then(|V| V.as_str())
		.map(str::to_string)
		|> Default);

	match TakePID(&OperationID) {
		Some(PID) => {
			dev_log!("git", "[Git] cancel op={} pid={}", OperationID, PID);

			#[cfg(unix)]
			{
				let _ = crate::ProcessManagement::HiddenCommand::Std("kill")
					.args(["-TERM", &PID.to_string()])
					.output();
			}

			#[cfg(windows)]
			{
				let _ =
					crate::ProcessManagement::HiddenCommand::Std("taskkill")
						.args(["/PID", &PID.to_string(), "/T", "/F"])
						.output();
			}
		},

		None => {
			dev_log!("git", "[Git] cancel op={} pid=<unknown>", OperationID);
		},
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::Struct::New("Git:HandleCancel"),
	)
}

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::SourceControl::Git::Shared::TakePID::Fn as TakePID,
	dev_log,
};
