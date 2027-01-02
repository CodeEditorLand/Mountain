//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner::Completion::On_File_Settled: fold one settled file copy into its job and the ledgers

impl super::super::Struct {
	/// Fold one settled file copy into its job and the ledgers.
	pub(in crate::Tauri::Asset_Proactor::Session::Owner) fn On_File_Settled(
		&mut self,

		Job_ID: u64,

		Op: RequestKey,

		Index: usize,

		Destination: String,

		Source: PathBuf,

		Bytes: u64,

		Outcome: Operation_Outcome<Task_Result, String>,

		out: &mut Outbox<Event>,
	) {
		let Record = File_Record_From(
			Index,
			Destination.clone(),
			Source.clone(),
			Bytes,
			Outcome,
			self.Options.Timeout,
		);

		match Record.Outcome {
			File_Outcome_Kind::Copied => {
				self.Counters.Files_Copied += 1;

				self.Counters.Bytes_Copied += Record.Bytes;
			},

			File_Outcome_Kind::Skipped_Unchanged => {
				self.Counters.Files_Skipped += 1;

				self.Counters.Bytes_Skipped += Record.Bytes;
			},

			File_Outcome_Kind::Failed => {
				self.Counters.Files_Failed += 1;
			},

			File_Outcome_Kind::Cancelled => {
				self.Counters.Files_Cancelled += 1;
			},

			File_Outcome_Kind::Timed_Out => {
				self.Counters.Files_Timed_Out += 1;
			},

			_ => {},
		}

		self.Record_File(Record {
			Job: Job_ID,

			Generation: self.Generation,

			Op,

			Destination: Destination.clone(),

			Source: Source.clone(),

			Outcome: Record.Outcome,

			Bytes: Record.Bytes,

			Message: Record.Message.clone(),
		});

		out.push(Event::File_Settled {
			Job: Job_ID,

			Destination,

			Outcome: Record.Outcome,

			Bytes: Record.Bytes,
		});

		if !self.Jobs.contains_key(&Job_ID) {
			// The job was superseded while the copy settled; the completion
			// is recorded as stale rather than applied to a newer job.
			self.Stale(Op, out);

			return;
		}

		let Some(Job) = self.Jobs.get_mut(&Job_ID) else {
			return;
		};

		Job.In_Flight_Files = Job.In_Flight_Files.saturating_sub(1);

		match Record.Outcome {
			File_Outcome_Kind::Copied => {
				Job.Copied += 1;

				Job.Bytes_Copied += Record.Bytes;
			},

			File_Outcome_Kind::Skipped_Unchanged => {
				Job.Skipped_Unchanged += 1;

				Job.Bytes_Skipped += Record.Bytes;
			},

			File_Outcome_Kind::Failed => {
				Job.Failed += 1;

				if Job.First_Failure.is_none() {
					Job.First_Failure = Some((
						Record_Kind::Failed,
						Record.Message.clone().unwrap_or_else(|| {
							String::from("asset copy failed")
						}),
					));
				}
			},

			File_Outcome_Kind::Cancelled => {
				Job.Cancelled += 1;
			},

			File_Outcome_Kind::Timed_Out => {
				Job.Timed_Out += 1;

				if Job.First_Failure.is_none() {
					Job.First_Failure = Some((
						Record_Kind::Timed_Out,
						Record.Message.clone().unwrap_or_else(|| {
							String::from("asset copy exceeded its deadline")
						}),
					));
				}
			},

			_ => {},
		}

		Job.Files.push(Record);

		if Job.First_Failure.is_some() {
			// Fail fast: stop dispatching further files for this job, keep
			// the already in-flight copies so their outcomes are recorded.
			let Pending = Job.Pending.len();

			Job.Pending.clear();

			Job.Abandoned += Pending;

			self.Counters.Files_Abandoned += Pending as u64;

			self.Job_Order.retain(|Each| *Each != Job_ID);
		}

		self.Publish();

		self.Finish_Files(Job_ID, out);
	}
}

use std::path::PathBuf;

use ::Reactor::{
	Actor::Outbox,
	Outcome as Operation_Outcome,
	RequestKey,
};

use crate::Tauri::Asset_Proactor::Outcome::{
	File_Record::File_Record_From::Fn as File_Record_From,
	Record::Struct as Record,
};
use crate::Tauri::Asset_Proactor::Protocol::Event::Enum as Event;
use crate::Tauri::Asset_Proactor::Session::Task_Result::Enum as Task_Result;
use crate::Tauri::Asset_Proactor::Vocabulary::{
	File_Outcome_Kind::Enum as File_Outcome_Kind,
	Record_Kind::Enum as Record_Kind,
};
