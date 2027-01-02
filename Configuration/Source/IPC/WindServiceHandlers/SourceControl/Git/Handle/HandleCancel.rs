//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Handle::HandleCancel: cancel a running git operation
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Result<Value, String>`: handles wire method
//!   `git:cancel(operationID)`; takes the PID registered for `<OperationID>`
//!   and tree-terminates it through
//!   `Hosted::Platform::Process::Native::Terminate_Tree::Fn(PID, Grace)` with
//!   the shared default kill grace (Unix `SIGTERM`/grace/`SIGKILL`; Windows
//!   tree `TerminateProcess`), then returns `null`.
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
//! - Behaviour change from the former shell-outs: the shared owner terminates
//!   the whole worker tree (a superset of the direct PID), uses `SIGTERM` then a
//!   grace then `SIGKILL` on Unix instead of `SIGTERM` alone, blocks up to that
//!   grace on Unix, and refuses PID `0` and the current process PID (Windows
//!   keeps a forced tree kill).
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

/// Terminates one spawned git PID through the shared tree-termination owner
/// (Unix `SIGTERM`/grace/`SIGKILL`, Windows tree `TerminateProcess`), ignoring
/// failures like the legacy handler did.
fn KillPID(PID: u32) {
	let Grace = Hosted::Process::Specification::Specification::New("").KillGrace;

	// swallow-policy: justified: cancel teardown terminates the git worker
	// process tree; cleanup only
	let _ = Hosted::Platform::Process::Native::Terminate_Tree::Fn(PID, Grace);
}

#[cfg(test)]
mod Test {
	use super::KillPID;

	#[test]
	fn KillPID_Zero_Is_A_Noop() { KillPID(0); }
}

use serde_json::Value;

#[cfg(not(feature = "ReactorGitProcess"))]
use crate::IPC::WindServiceHandlers::SourceControl::Git::Shared::TakePID::Fn as TakePID;
use crate::dev_log;
