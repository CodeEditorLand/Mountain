//! # MountainComposition::Tauri::Asset_Proactor::Outcome::Job_Record: one bounded job outcome-ledger row

/// One bounded job outcome-ledger row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Monotonic job id.
	pub Job: u64,

	/// `Base` the job ran for.
	pub Base: PathBuf,

	/// Stage mode the job ran.
	pub Mode: Mode,

	/// Session generation the job was admitted under.
	pub Generation: u64,

	/// How the job settled.
	pub Outcome: Record_Kind,

	/// Files in the accepted plan (zero before planning or when skipped).
	pub Files: usize,

	/// Files written from a source.
	pub Copied: usize,

	/// Files skipped unchanged.
	pub Skipped_Unchanged: usize,

	/// Files whose copy failed.
	pub Failed: usize,

	/// Bytes written by the job.
	pub Bytes_Copied: u64,

	/// Failure/cancellation detail for non-success rows.
	pub Message: Option<String>,
}

use std::path::PathBuf;

use crate::Tauri::Asset_Proactor::Vocabulary::{
	Mode::Enum as Mode,
	Record_Kind::Enum as Record_Kind,
};
