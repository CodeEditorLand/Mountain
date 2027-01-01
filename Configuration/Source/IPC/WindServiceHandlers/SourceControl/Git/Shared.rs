//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Shared: shared git state and helpers
//!
//! ## Contract
//!
//! - `RunningProcesses() -> &'static BBTreeMap<String, u32>`: returns the
//!   process-wide registry of spawned git PIDs keyed by operation id,
//!   initialized on first use through `OnceLock`.
//! - `MUST` expose one registry to every `Git` child so `RegisterPID`,
//!   `TakePID` and `ClearPID` observe the same entries.
//! - `MUST` declare the children `AsStringArray`, `ClearPID`, `RegisterPID`,
//!   `ResolveCWD`, `RunGit`, `RunningProcesses` and `TakePID`.
//!
//! ## Limits
//!
//! - The registry has no eviction or capacity bound; entries are removed only
//!   by `TakePID` or `ClearPID`.
//! - Nothing is killed when an entry is dropped from the map.
//! - With the opt-in `ReactorGitProcess` Cargo feature the map is no longer
//!   written or read: `Git::Process::GitProcessActor` owns running PIDs and
//!   cancellation state. The legacy accessors remain compiled only for the
//!   default (feature-off) branch.
//!
//! Cohesive mechanism: `RunningProcesses` is the shared registry accessor
//! used by the `ClearPID`, `RegisterPID`, `TakePID` and `RunningProcesses`
//! children.

/// Returns the process-wide map from operation id to spawned git PID.
pub(crate) fn RunningProcesses() -> &'static BBTreeMap<String, u32> {
	static Slot: OnceLock<BBTreeMap<String, u32>> = OnceLock::new();

	Slot.get_or_init(BBTreeMap::new)
}

pub mod AsStringArray;

pub mod ClearPID;

pub mod RegisterPID;

pub mod ResolveCWD;

pub mod RunGit;

pub mod RunningProcesses;

pub mod TakePID;

use std::sync::OnceLock;

use bbtree::BBTreeMap;
