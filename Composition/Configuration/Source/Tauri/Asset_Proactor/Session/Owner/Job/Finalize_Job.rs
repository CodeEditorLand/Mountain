//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner::Job::Finalize_Job: remove one live job, reply to its waiters and record its outcome

impl super::super::Struct {
	/// Remove one live job, reply to its waiters and record its outcome.
	pub(in crate::Tauri::Asset_Proactor::Session::Owner) fn Finalize_Job(&mut self, Job_ID: u64, out: &mut Outbox<Event>) {
		let Some(Job) = self.Jobs.remove(&Job_ID) else {
			return;
		};

		self.Job_Order.retain(|Each| *Each != Job_ID);

		let Job_Report = Report_Of(&Job);

		let (Outcome, Reply): (Record_Kind, Result<Report, Failure>) =
			match &Job.First_Failure {
				Some((Kind, Message)) => {
					let Kind = *Kind;

					(
						Kind,
						Err(Failure {
							Kind,

							Message: Message.clone(),

							Report: Job_Report.clone(),
						}),
					)
				},

				None => (Record_Kind::Completed, Ok(Job_Report.clone())),
			};

		match Outcome {
			Record_Kind::Completed => self.Counters.Jobs_Completed += 1,

			Record_Kind::Failed => self.Counters.Jobs_Failed += 1,

			Record_Kind::Cancelled => self.Counters.Jobs_Cancelled += 1,

			Record_Kind::Timed_Out => self.Counters.Jobs_Timed_Out += 1,

			Record_Kind::Invalidated => self.Counters.Jobs_Invalidated += 1,

			Record_Kind::Stale | Record_Kind::Rejected => {},
		}

		let Message = match &Reply {
			Ok(_) => None,

			Err(Failure) => Some(Failure.Message.clone()),
		};

		self.Record_Job(Job_Record {
			Job: Job.ID,

			Base: Job.Base.clone(),

			Mode: Job.Mode,

			Generation: Job.Generation,

			Outcome,

			Files: Job.Total_Files,

			Copied: Job.Copied,

			Skipped_Unchanged: Job.Skipped_Unchanged,

			Failed: Job.Failed,

			Bytes_Copied: Job.Bytes_Copied,

			Message: Message.clone(),
		});

		out.push(Event::Settled {
			Job: Job.ID,

			Base: Job.Base.clone(),

			Mode: Job.Mode,

			Outcome,

			Copied: Job.Copied,

			Skipped_Unchanged: Job.Skipped_Unchanged,

			Failed: Job.Failed,

			Bytes_Copied: Job.Bytes_Copied,

			Message,
		});

		for Waiter in Job.Waiters {
			let _ = Waiter.send(Reply.clone());
		}

		self.Publish();
	}
}

use ::Reactor::Actor::Outbox;

use crate::Tauri::Asset_Proactor::Outcome::{
	Failure::Struct as Failure,
	Job_Record::Struct as Job_Record,
	Report::Struct as Report,
};
use crate::Tauri::Asset_Proactor::Protocol::Event::Enum as Event;
use crate::Tauri::Asset_Proactor::Session::Owner::Report_Of::Fn as Report_Of;
use crate::Tauri::Asset_Proactor::Vocabulary::Record_Kind::Enum as Record_Kind;
