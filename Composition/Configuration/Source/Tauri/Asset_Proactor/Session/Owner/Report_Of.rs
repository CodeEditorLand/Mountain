//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner::Report_Of: assemble the immutable report of one job

/// Assemble the immutable report of one job (files in destination order).
pub(super) fn Fn(Job: &Job) -> Report {
	let mut Files = Job.Files.clone();

	Files.sort_by(|Left, Right| Left.Destination.cmp(&Right.Destination));

	Report {
		Base: Job.Base.clone(),

		Mode: Job.Mode,

		Skipped: Job.Skipped,

		Files,

		Copied: Job.Copied,

		Skipped_Unchanged: Job.Skipped_Unchanged,

		Failed: Job.Failed,

		Cancelled: Job.Cancelled,

		Timed_Out: Job.Timed_Out,

		Abandoned: Job.Abandoned,

		Bytes_Copied: Job.Bytes_Copied,

		Bytes_Skipped: Job.Bytes_Skipped,

		Embedded: Job.Embedded,
	}
}

use crate::Tauri::Asset_Proactor::Outcome::Report::Struct as Report;
use crate::Tauri::Asset_Proactor::Session::Job::Struct as Job;
