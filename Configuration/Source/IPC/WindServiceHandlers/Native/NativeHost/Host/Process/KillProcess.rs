//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::KillProcess: force-kill a process
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Result<Value, String>`: tree-terminates the
//!   PID in argument 0 (truncated to `u32`) through
//!   `Hosted::Platform::Process::Native::Terminate_Tree::Fn(PID, Grace)` with
//!   the shared default kill grace, returning `null`.
//! - Refuses PID `0` or a missing/non-integer argument when ... returns `null`
//!   without signalling anything (mechanism: early `if PID == 0` return; the
//!   shared owner also refuses PID `0` and the current process).
//! - Refuses a signal or termination failure when ... ignored, still returning
//!   `null` (mechanism: `let _` on the owner call).
//!
//! ## Limits
//!
//! - Does not verify the PID exists, belongs to a child of this process, or was
//!   killed.
//! - Behaviour change from the former shell-out: the shared owner terminates the
//!   whole process tree (a superset of the direct PID), uses `SIGTERM` then a
//!   grace then `SIGKILL` on Unix instead of immediate `kill -9`, blocks up to
//!   that grace, and refuses the current process PID.
//! - Truncates argument 0 to `u32`.
//! - Always `Ok`, never `Err`.

/// Tree-terminates the argument-0 PID and returns `null`.
pub async fn Fn(Arguments: Vec<Value>) -> Result<Value, String> {
	let PID = Requested_PID(&Arguments);

	if PID == 0 {
		return Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::DiscardReasonRow::New(
				"NativeHost:KillProcess",
			),
		);
	}

	dev_log!("process", "nativeHost:killProcess pid={}", PID);

	let Grace = Hosted::Process::Specification::Specification::New("").KillGrace;

	// swallow-policy: justified: teardown tree termination of a process; a
	// failed signal is an expected failure when it already exited
	let _ = Hosted::Platform::Process::Native::Terminate_Tree::Fn(PID, Grace);

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"NativeHost:KillProcess",
		),
	)
}

/// The requested PID from argument 0, or `0` when absent or non-integer.
fn Requested_PID(Arguments: &[Value]) -> u32 {
	Arguments
		.get(0)
		.and_then(::serde_json::Value::as_u64)
		.unwrap_or(0) as u32
}

#[cfg(test)]
mod Test {
	use serde_json::Value;

	use super::Requested_PID;

	#[test]
	fn Requested_PID_Defaults_To_Zero_For_Missing_Or_Non_Integer() {
		assert_eq!(Requested_PID(&[]), 0);

		assert_eq!(Requested_PID(&[Value::from(0u64)]), 0);

		assert_eq!(Requested_PID(&[Value::from("4242")]), 0);

		assert_eq!(Requested_PID(&[Value::from(4242u64)]), 4242);
	}
}

use serde_json::Value;

use crate::dev_log;
