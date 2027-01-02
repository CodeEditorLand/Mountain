//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner::Job::Abort_Job: stop a job from dispatching more files and settle it once no copy is in flight

impl super::super::Struct {
	/// Stop a job from dispatching more files and settle it once no copy is
	/// still in flight. The first failure recorded wins.
	pub(in crate::Tauri::Asset_Proactor::Session::Owner) fn Abort_Job(
		&mut self,

		Job_ID: u64,

		Kind: Record_Kind,

		Message: String,

		out: &mut Outbox<Event>,
	) {
		let (Pending, Remaining) = match self.Jobs.get_mut(&Job_ID) {
			Some(Job) => {
				if Job.First_Failure.is_none() {
					Job.First_Failure = Some((Kind, Message));
				}

				let Pending = Job.Pending.len();

				Job.Pending.clear();

				Job.Abandoned += Pending;

				(Pending, Job.In_Flight_Files)
			},

			None => return,
		};

		self.Counters.Files_Abandoned += Pending as u64;

		self.Job_Order.retain(|Each| *Each != Job_ID);

		if Remaining == 0 {
			self.Finalize_Job(Job_ID, out);
		}
	}
}

use ::Reactor::Actor::Outbox;

use crate::Tauri::Asset_Proactor::Protocol::Event::Enum as Event;
use crate::Tauri::Asset_Proactor::Vocabulary::Record_Kind::Enum as Record_Kind;
