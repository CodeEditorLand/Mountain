//! # LibraryMountain::ApplicationState::DTO::Surface::TerminalStateDTO::ProcessKillerHandle: process termination handle

/// Thread-safe handle that can terminate the shell process independently of
/// the `Child` owned by the exit-watcher task. `portable_pty::ChildKiller`
/// keeps a duplicated OS process handle (Windows) or pid (Unix), so
/// `DisposeTerminal` can stop the shell even while `Child::wait` is blocked in
/// the watcher task. Not `Clone` / `Serialize`; the surrounding struct wraps it
/// in an `Arc` and marks the field `#[serde(skip)]`.
pub type TerminalStateDTOProcessKillerHandle =
	Arc<parking_lot::Mutex<Box<dyn portable_pty::ChildKiller + Send + Sync>>>;

use std::sync::Arc;
