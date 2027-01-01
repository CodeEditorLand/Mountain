//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Handle::HandleCancel: cancel a running git operation
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Result<Value, String>`: handles wire method
//!   `git:cancel(operationID)`; takes the PID registered for `<OperationID>`
//!   and sends SIGTERM (Unix) or `taskkill /PID <pid> /T /F` (Windows), then
//!   returns `null`.
//! - With the opt-in `ReactorGitProcess` Cargo feature the lookup is
//!   `Git::Process::Cancel(&OperationID)`: the `GitProcessActor` cancels every
//!   tracked invocation sharing the wire operation id, signals their workers
//!   and returns the PIDs to terminate here. Without the feature the legacy
//!   `TakePID` registry lookup below is unchanged.
//! - Refuses an unknown or empty id by logging and returning `null` instead of
//!   an error (mechanism: `match` on `Option`).
//!
//! ## Limits
//!
//! - Kill-command failures are ignored; the handler does not wait for or
//!   confirm process exit.
//! - A PID is consumed on cancel, so a second cancel for the same id is a no-op
//!   on the legacy branch; under the actor branch a second cancel for an
//!   already-cancelling invocation is reported as `AlreadyCancelling` and its
//!   PID is returned again without firing a second signal.

/// Cancels the git operation named by `<Arguments>[0]`.
///
/// # Errors
///
/// Never returns `Err`; an unknown operation id is a logged no-op.
pub async fn Fn(Arguments: Vec<Value>) -> Result<Value, String> {
	let OperationID = M!(Arguments
		.get(0)
		.and_then(|V| V.as_str())
		.map(str::to_string)
		|> Default);

	#[cfg(feature = "ReactorGitProcess")]
	{
		match crate::IPC::WindServiceHandlers::SourceControl::Git::Process::Cancel(
			&OperationID,
		)
		.await
		{
			Some(
				crate::IPC::WindServiceHandlers::SourceControl::Git::Process::Outcome::CancelOutcome {
					Matched,
					PIDs,
					QueuedCancelled,
					AlreadyCancelling,
				},
			) if Matched > 0 => {
				dev_log!(
					"git",

					"[Git] cancel op={} matched={} queued={} already-cancelling={} pids={:?}",

					OperationID,

					Matched,

					QueuedCancelled,

					AlreadyCancelling,

					PIDs
				);

				for PID in PIDs {
					KillPID(PID);
				}
			},

			_ => {
				dev_log!(
					"git",

					"[Git] cancel op={} pid=<unknown>",

					OperationID
				);
			},
		}
	}

	#[cfg(not(feature = "ReactorGitProcess"))]
	{
		match TakePID(&OperationID) {
			Some(PID) => {
				dev_log!("git", "[Git] cancel op={} pid={}", OperationID, PID);

				KillPID(PID);
			},

			None => {
				dev_log!(
					"git",
					"[Git] cancel op={} pid=<unknown>",
					OperationID
				);
			},
		}
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Git:HandleCancel",
		),
	)
}

/// Terminates one spawned git PID (SIGTERM on Unix, `taskkill /T /F` on
/// Windows), ignoring kill-command failures like the legacy handler did.
fn KillPID(PID: u32) {
	#[cfg(unix)]
	{
		// swallow-policy: justified: cancel teardown terminates the git worker
		// process; cleanup only
		let _ = Hosted::Process::Run::Block(
			&Hosted::Process::Specification::New("kill")
				.With_Arguments([String::from("-TERM"), PID.to_string()]),
			&Hosted::Process::Cancellation::New(),
		);
	}

	#[cfg(windows)]
	{
		// swallow-policy: justified: cancel teardown terminates the git worker
		// process tree; cleanup only
		let _ = Hosted::Process::Run::Block(
			&Hosted::Process::Specification::New("taskkill").With_Arguments([
				String::from("/PID"),
				PID.to_string(),
				String::from("/T"),
				String::from("/F"),
			]),
			&Hosted::Process::Cancellation::New(),
		);
	}

	#[cfg(not(any(unix, windows)))]
	{
		let _ = PID;
	}
}

use serde_json::Value;

#[cfg(not(feature = "ReactorGitProcess"))]
use crate::IPC::WindServiceHandlers::SourceControl::Git::Shared::TakePID::Fn as TakePID;
use crate::dev_log;
