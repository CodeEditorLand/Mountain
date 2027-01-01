//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Limits: bounds for the git process actor
//!
//! ## Contract
//!
//! - `Default::default()` bounds concurrency (`MaxInFlight`, 8), the waiting
//!   queue (`MaxQueue`, 64), the recent-outcome ledger (`MaxLedger`, 64), the
//!   actor mailbox (`CommandCapacity`, 256) and the whole-invocation deadline
//!   (`ExecTimeout`, the shared `GitExecTimeout` 30 s constant).
//! - Every ceiling is clamped to at least one by `GitProcessActor::new`; the
//!   handle applies `ExecTimeout` as one total deadline covering queue wait and
//!   process execution.
//!
//! ## Limits
//!
//! - Pure value type: it carries no state and performs no I/O.

use std::time::Duration;

/// Bounds applied by `GitProcessActor` and its handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
	/// Maximum number of concurrently running `git` invocations.
	pub MaxInFlight: usize,

	/// Maximum number of invocations waiting for a concurrency slot.
	pub MaxQueue: usize,

	/// Maximum entries kept in the recent-outcome ledger.
	pub MaxLedger: usize,

	/// Bounded command mailbox capacity used by `Handle`.
	pub CommandCapacity: usize,

	/// One total deadline per invocation, including queue wait.
	pub ExecTimeout: Duration,
}

impl Default for Limits {
	fn default() -> Self {
		Self {
			MaxInFlight: 8,

			MaxQueue: 64,

			MaxLedger: 64,

			CommandCapacity: 256,

			ExecTimeout: super::super::Shared::RunGit::GitExecTimeout::Const,
		}
	}
}
