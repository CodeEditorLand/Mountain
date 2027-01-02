//! # MountainComposition::Tauri::Asset_Proactor::Outcome::File_Record: per-file outcome of one settled copy operation

/// Per-file outcome of one settled copy operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Index of the file in the plan's sorted `Files` list.
	pub Index: usize,

	/// Slash-normalized destination relative to `Target/frontend`.
	pub Destination: String,

	/// Source file path.
	pub Source: PathBuf,

	/// How the file settled.
	pub Outcome: File_Outcome_Kind,

	/// Source byte length (bytes copied or skipped).
	pub Bytes: u64,

	/// Failure/cancellation detail for non-success rows.
	pub Message: Option<String>,
}

pub mod File_Record_From;

use std::path::PathBuf;

use crate::Tauri::Asset_Proactor::Vocabulary::File_Outcome_Kind::Enum as File_Outcome_Kind;
