//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner::Command::Supersede: supersede every live job and in-flight operation

impl super::super::Struct {
	/// Supersede every live job and in-flight operation: reply to waiters,
	/// record job rows and ask `Operations` to cancel the drained entries.
	pub(in crate::Tauri::Asset_Proactor::Session::Owner) fn Supersede(
		&mut self,

		Reason: &str,

		Kind: Record_Kind,

		out: &mut Outbox<Event>,
	) -> usize {
		let Jobs: Vec<Job> = std::mem::take(&mut self.Jobs)
			.into_iter()
			.map(|(_, Job)| Job)
			.collect();

		self.Job_Order.clear();

		let Count = Jobs.len();

		for Job in Jobs {
			let Pending = Job.Pending.len();

			self.Counters.Files_Abandoned += Pending as u64;

			self.Counters.Jobs_Invalidated += 1;

			let mut Job_Report = Report_Of(&Job);

			Job_Report.Abandoned += Pending;

			let Failure = Failure {
				Kind,

				Message: Reason.to_string(),

				Report: Job_Report.clone(),
			};

			self.Record_Job(Job_Record {
				Job: Job.ID,

				Base: Job.Base.clone(),

				Mode: Job.Mode,

				Generation: Job.Generation,

				Outcome: Kind,

				Files: Job.Total_Files,

				Copied: Job.Copied,

				Skipped_Unchanged: Job.Skipped_Unchanged,

				Failed: Job.Failed,

				Bytes_Copied: Job.Bytes_Copied,

				Message: Some(Reason.to_string()),
			});

			out.push(Event::Settled {
				Job: Job.ID,

				Base: Job.Base.clone(),

				Mode: Job.Mode,

				Outcome: Kind,

				Copied: Job.Copied,

				Skipped_Unchanged: Job.Skipped_Unchanged,

				Failed: Job.Failed,

				Bytes_Copied: Job.Bytes_Copied,

				Message: Some(Reason.to_string()),
			});

			for Waiter in Job.Waiters {
				let _ = Waiter.send(Err(Failure.clone()));
			}
		}

		let Flights: Vec<(RequestKey, Flight)> =
			std::mem::take(&mut self.Flights).into_iter().collect();

		for (Key, Flight) in Flights {
			match Flight.Kind {
				Flight_Kind::Plan_Only { Reply } => {
					let _ = Reply
						.send(Err(Failure::Refused(Kind, Reason.to_string())));

					self.Counters.Stages_Failed += 1;
				},

				Flight_Kind::Job_File { .. } => {
					self.Counters.Files_Invalidated += 1;
				},

				Flight_Kind::Job_Plan { .. }
				| Flight_Kind::Job_Embed { .. } => {
					self.Counters.Stages_Failed += 1;
				},
			}

			if let Some(Operations) = self.Operations.clone() {
				let _ = Hosted::Execution::Spawn::Owned(
					Hosted::Execution::Lane::ExecutionLane::Background,
					async move {
						let _ = Operations.cancel(Key).await;
					},
				);
			}
		}

		Count
	}
}

use ::Reactor::{
	Actor::Outbox,
	RequestKey,
};

use crate::Tauri::Asset_Proactor::Outcome::{
	Failure::Struct as Failure,
	Job_Record::Struct as Job_Record,
};
use crate::Tauri::Asset_Proactor::Protocol::Event::Enum as Event;
use crate::Tauri::Asset_Proactor::Session::{
	Flight::Struct as Flight,
	Flight_Kind::Enum as Flight_Kind,
	Job::Struct as Job,
};
use crate::Tauri::Asset_Proactor::Session::Owner::Report_Of::Fn as Report_Of;
use crate::Tauri::Asset_Proactor::Vocabulary::Record_Kind::Enum as Record_Kind;
