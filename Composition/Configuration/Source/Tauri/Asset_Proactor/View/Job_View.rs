//! # MountainComposition::Tauri::Asset_Proactor::View::Job_View: one live job as seen through Snapshot and Subscribe

/// One live job as seen through `Handle::Snapshot()` / `Handle::Subscribe()`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	pub Job: u64,

	pub Base: PathBuf,

	pub Mode: Mode,

	pub Generation: u64,

	pub Phase: Phase,

	pub Total_Files: usize,

	pub Settled_Files: usize,

	pub Pending_Files: usize,

	pub In_Flight_Files: usize,

	pub Copied: usize,

	pub Skipped_Unchanged: usize,

	pub Failed: usize,

	pub Bytes_Copied: u64,

	/// Number of callers waiting on this job, including the first.
	pub Waiters: usize,
}

use std::path::PathBuf;

use crate::Tauri::Asset_Proactor::Vocabulary::{
	Mode::Enum as Mode,
	Phase::Enum as Phase,
};
