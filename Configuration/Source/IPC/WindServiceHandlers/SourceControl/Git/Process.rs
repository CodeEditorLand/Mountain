//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Process: opt-in git process actor facade
//!
//! ## Contract
//!
//! - `Execute(OperationID, Args, CWD) -> Result<(i32, String, String),
//!   String>`: runs one `git` invocation through the process-wide
//!   `GitProcessActor` handle and returns the legacy `(exit_code, stdout,
//!   stderr)` shape (or the legacy error strings). `RunGit::Fn` delegates here
//!   when the `ReactorGitProcess` feature is compiled.
//! - `Cancel(OperationID) -> Option<CancelOutcome>`: cancels every tracked
//!   invocation sharing the wire operation id and returns the PIDs the caller
//!   must terminate. `HandleCancel::Fn` delegates here under the feature.
//! - `Snapshot()` / `Shutdown()` / `Status()` expose the latest immutable actor
//!   snapshot, close the actor to new invocations, and return the published
//!   status for observation.
//!
//! ## Opt-in actor (`ReactorGitProcess`)
//!
//! - With the `ReactorGitProcess` Cargo feature the PID registry, in-flight
//!   accounting and cancellation state are owned by the single-owner
//!   `GitProcessActor` (`Process/Actor.rs`) behind `Handle`: typed
//!   commands/events, per-invocation generations with stale completion
//!   rejection, bounded concurrency (`Limits::MaxInFlight`) and FIFO queue
//!   (`Limits::MaxQueue`), cancellation signals plus PID hand-off to
//!   `git:cancel`, one total deadline per invocation, an immutable
//!   `Latest<Arc<Status>>` snapshot, bounded ledger/counters and `Shutdown`.
//! - Without the feature (the default) the legacy `RunGit::Fn` and
//!   `HandleCancel::Fn` branches are unchanged and the process-global
//!   `RunningProcesses` map remains the only owner.
//! - Both paths keep the same wire shapes: `git:exec` still returns `{exitCode,
//!   stderr, stdout}`, `git:cancel` still returns `null`, and every other git
//!   handler still receives `Result<(i32, String, String), String>` from
//!   `RunGit`.
//!
//! ## Limits
//!
//! - Process-local and not persisted to disk: a new Mountain process starts
//!   with an empty registry.
//! - Under the feature the legacy `RunningProcesses` map is no longer written
//!   or read (no second owner); its modules remain compiled only as the
//!   default-branch implementation.
//! - The actor does not emit renderer events; the wire handlers keep their
//!   existing response paths.
//! - `Status()`/`Snapshot()` are Rust APIs only (not yet wired to DebugREPL
//!   `state`/`call`); `gates` reports whether the feature was compiled.

#[cfg(feature = "ReactorGitProcess")]
#[path = "Process/Actor.rs"]
pub mod Actor;

#[cfg(feature = "ReactorGitProcess")]
#[path = "Process/Command.rs"]
pub mod Command;

#[cfg(feature = "ReactorGitProcess")]
#[path = "Process/Event.rs"]
pub mod Event;

#[cfg(feature = "ReactorGitProcess")]
#[path = "Process/Handle.rs"]
pub mod Handle;

#[cfg(feature = "ReactorGitProcess")]
#[path = "Process/Limits.rs"]
pub mod Limits;

#[cfg(feature = "ReactorGitProcess")]
#[path = "Process/Outcome.rs"]
pub mod Outcome;

#[cfg(feature = "ReactorGitProcess")]
#[path = "Process/Snapshot.rs"]
pub mod Snapshot;

#[cfg(feature = "ReactorGitProcess")]
#[path = "Process/Status.rs"]
pub mod Status;

#[cfg(all(test, feature = "ReactorGitProcess"))]
#[path = "Process/Test.rs"]
pub mod ActorTests;

#[cfg(feature = "ReactorGitProcess")]
static GlobalHandle: once_cell::sync::Lazy<Handle::Handle> =
	once_cell::sync::Lazy::new(Handle::Handle::new);

#[cfg(feature = "ReactorGitProcess")]
fn Global() -> &'static Handle::Handle { &GlobalHandle }

/// Runs one `git` invocation through the process-wide actor handle.
///
/// # Errors
///
/// Returns an error string when the actor is closed or overloaded, when
/// spawning or waiting fails, or when the total deadline expires.
#[cfg(feature = "ReactorGitProcess")]
pub async fn Execute(
	OperationID: &str,

	Args: &[String],

	CWD: Option<&str>,
) -> Result<(i32, String, String), String> {
	Global().Execute(OperationID, Args, CWD).await
}

/// Cancels every tracked invocation sharing `OperationID`.
#[cfg(feature = "ReactorGitProcess")]
pub async fn Cancel(OperationID: &str) -> Option<Outcome::CancelOutcome> {
	Global().Cancel(OperationID).await
}

/// Captures every tracked invocation in arrival order.
#[cfg(feature = "ReactorGitProcess")]
pub async fn Snapshot() -> Option<Snapshot::Snapshot> {
	Global().Snapshot().await
}

/// Closes the actor to new invocations and signals tracked work.
#[cfg(feature = "ReactorGitProcess")]
pub async fn Shutdown() -> Option<Outcome::ShutdownOutcome> {
	Global().Shutdown().await
}

/// Latest immutable actor status snapshot.
#[cfg(feature = "ReactorGitProcess")]
pub fn Status() -> std::sync::Arc<Status::Status> { Global().Snapshot_Status() }
