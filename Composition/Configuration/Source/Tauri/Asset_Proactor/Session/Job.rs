//! # MountainComposition::Tauri::Asset_Proactor::Session::Job: one admitted materialization job owned by the session

/// One admitted materialization job owned by the session.
pub(super) struct Struct {
	pub(super) ID: u64,

	pub(super) Generation: u64,

	pub(super) Base: PathBuf,

	pub(super) Mode: Mode,

	pub(super) Target: PathBuf,

	pub(super) Phase: Phase,

	pub(super) Pending: VecDeque<(usize, Planned_File)>,

	pub(super) Files: Vec<File_Record>,

	pub(super) Total_Files: usize,

	pub(super) In_Flight_Files: usize,

	pub(super) Copied: usize,

	pub(super) Skipped_Unchanged: usize,

	pub(super) Failed: usize,

	pub(super) Cancelled: usize,

	pub(super) Timed_Out: usize,

	pub(super) Abandoned: usize,

	pub(super) Bytes_Copied: u64,

	pub(super) Bytes_Skipped: u64,

	pub(super) First_Failure: Option<(Record_Kind, String)>,

	pub(super) Embedded: Option<crate::Tauri::Embedded_Assets::Summary>,

	pub(super) Skipped: Option<Skip_Reason>,

	pub(super) Stage_Submitted: bool,

	pub(super) Cancelling: bool,

	pub(super) Waiters: Vec<oneshot::Sender<Result<Report, Failure>>>,
}

use std::{
	collections::VecDeque,
	path::PathBuf,
};

use tokio::sync::oneshot;

use crate::Tauri::Asset_Plan::{
	File as Planned_File,
	Skip as Skip_Reason,
};
use crate::Tauri::Asset_Proactor::Outcome::{
	Failure::Struct as Failure,
	File_Record::Struct as File_Record,
	Report::Struct as Report,
};
use crate::Tauri::Asset_Proactor::Vocabulary::{
	Mode::Enum as Mode,
	Phase::Enum as Phase,
	Record_Kind::Enum as Record_Kind,
};
