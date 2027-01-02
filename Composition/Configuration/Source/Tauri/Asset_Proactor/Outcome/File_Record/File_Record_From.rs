//! # MountainComposition::Tauri::Asset_Proactor::Outcome::File_Record::File_Record_From: fold one settled file operation into a per-file record

/// Fold one settled file operation into a per-file record.
pub(in crate::Tauri::Asset_Proactor) fn Fn(
	Index: usize,

	Destination: String,

	Source: PathBuf,

	Bytes: u64,

	Outcome: Operation_Outcome<Task_Result, String>,

	Timeout: Duration,
) -> File_Record {
	let (Kind, Actual_Bytes, Message) = match Outcome {
		Operation_Outcome::Completed(Task_Result::Copied(Record)) => {
			(Record.Outcome, Record.Bytes, Record.Message)
		},

		Operation_Outcome::Completed(_) => {
			(
				File_Outcome_Kind::Failed,
				Bytes,
				Some(String::from("asset copy returned an unexpected result")),
			)
		},

		Operation_Outcome::Failed(Why) | Operation_Outcome::Degraded(Why) => {
			(File_Outcome_Kind::Failed, Bytes, Some(Why))
		},

		Operation_Outcome::Cancelled => {
			(
				File_Outcome_Kind::Cancelled,
				Bytes,
				Some(String::from("asset copy was cancelled")),
			)
		},

		Operation_Outcome::TimedOut => {
			(
				File_Outcome_Kind::Timed_Out,
				Bytes,
				Some(format!("asset copy exceeded the {Timeout:?} deadline")),
			)
		},
	};

	File_Record {
		Index,

		Destination,

		Source,

		Outcome: Kind,

		Bytes: Actual_Bytes,

		Message,
	}
}

use std::path::PathBuf;
use std::time::Duration;

use ::Reactor::Outcome as Operation_Outcome;

use super::Struct as File_Record;
use crate::Tauri::Asset_Proactor::Session::Task_Result::Enum as Task_Result;
use crate::Tauri::Asset_Proactor::Vocabulary::File_Outcome_Kind::Enum as File_Outcome_Kind;
