//! # MountainComposition::Tauri::Asset_Proactor::Outcome::Report: typed result of one materialization job

/// Typed result of one materialization job.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// `Base` the job ran for.
	pub Base: PathBuf,

	/// Stage mode the job ran.
	pub Mode: Mode,

	/// `Plan::Skipped` reason when the job did nothing.
	pub Skipped: Option<Skip_Reason>,

	/// Per-file outcomes of settled copy operations, sorted by `Destination`.
	pub Files: Vec<File_Record>,

	/// Files written from a source.
	pub Copied: usize,

	/// Files skipped because the destination already matched.
	pub Skipped_Unchanged: usize,

	/// Files whose copy failed.
	pub Failed: usize,

	/// In-flight copies settled `Cancelled`.
	pub Cancelled: usize,

	/// In-flight copies settled `Timed_Out`.
	pub Timed_Out: usize,

	/// Planned files never dispatched because the job stopped early.
	pub Abandoned: usize,

	/// Bytes written by this job.
	pub Bytes_Copied: u64,

	/// Bytes left untouched because unchanged.
	pub Bytes_Skipped: u64,

	/// Summary of the `Embedded_Assets` stage for `Mode::Materialize`.
	pub Embedded: Option<crate::Tauri::Embedded_Assets::Summary>,
}

pub mod Empty;

use crate::Tauri::Asset_Plan::Skip as Skip_Reason;
use crate::Tauri::Asset_Proactor::Outcome::File_Record::Struct as File_Record;
use crate::Tauri::Asset_Proactor::Vocabulary::Mode::Enum as Mode;
