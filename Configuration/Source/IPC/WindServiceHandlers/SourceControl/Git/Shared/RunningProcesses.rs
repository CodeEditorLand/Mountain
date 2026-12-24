//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Shared::RunningProcesses: expose the PID registry
//!
//! ## Contract
//!
//! - `Fn() -> &'static BBTreeMap<String, u32>`: returns the global PID registry
//!   used for cancel-by-`<OperationID>`, delegating to
//!   `super::RunningProcesses`.
//!
//! ## Limits
//!
//! - Returns a shared reference, not a snapshot; callers can mutate the map and
//!   see each other's changes.

/// Returns the global operation-id-to-PID registry.
pub fn Fn() -> &'static BBTreeMap<String, u32> { super::RunningProcesses() }

use bbtree::BBTreeMap;
