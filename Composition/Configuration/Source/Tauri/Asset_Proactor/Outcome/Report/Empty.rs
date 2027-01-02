//! # MountainComposition::Tauri::Asset_Proactor::Outcome::Report::Empty: empty report with zero counters

impl super::Struct {
	/// An empty report with zero counters (used for refusals before a job
	/// exists).
	pub fn Empty() -> Self {
		Self {
			Base: PathBuf::new(),

			Mode: Mode::Materialize,

			Skipped: None,

			Files: Vec::new(),

			Copied: 0,

			Skipped_Unchanged: 0,

			Failed: 0,

			Cancelled: 0,

			Timed_Out: 0,

			Abandoned: 0,

			Bytes_Copied: 0,

			Bytes_Skipped: 0,

			Embedded: None,
		}
	}
}

use std::path::PathBuf;

use crate::Tauri::Asset_Proactor::Vocabulary::Mode::Enum as Mode;
