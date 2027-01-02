//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner::Job::Finish_Files: move a job whose files all settled to the embed stage or to settlement

impl super::super::Struct {
	/// Move a job whose files all settled on to the embed stage or to
	/// settlement.
	pub(in crate::Tauri::Asset_Proactor::Session::Owner) fn Finish_Files(&mut self, Job_ID: u64, out: &mut Outbox<Event>) {
		let (Job_Mode, Has_Failure, In_Flight, Pending) =
			match self.Jobs.get(&Job_ID) {
				Some(Job) => {
					(
						Job.Mode,
						Job.First_Failure.is_some(),
						Job.In_Flight_Files,
						Job.Pending.len(),
					)
				},

				None => return,
			};

		if In_Flight > 0 || Pending > 0 {
			return;
		}

		if Has_Failure {
			self.Finalize_Job(Job_ID, out);

			return;
		}

		if Job_Mode == Mode::Materialize {
			if let Some(Job) = self.Jobs.get_mut(&Job_ID) {
				if !Job.Stage_Submitted {
					Job.Phase = Phase::Embedding;
				}
			}
		} else {
			self.Finalize_Job(Job_ID, out);
		}
	}
}

use ::Reactor::Actor::Outbox;

use crate::Tauri::Asset_Proactor::Protocol::Event::Enum as Event;
use crate::Tauri::Asset_Proactor::Vocabulary::{
	Mode::Enum as Mode,
	Phase::Enum as Phase,
};
