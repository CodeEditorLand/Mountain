//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner::Completion::On_Embed_Settled: fold one settled embed stage into its job

impl super::super::Struct {
	/// Fold one settled embed stage into its job.
	pub(in crate::Tauri::Asset_Proactor::Session::Owner) fn On_Embed_Settled(
		&mut self,

		Job_ID: u64,

		Outcome: Operation_Outcome<Task_Result, String>,

		out: &mut Outbox<Event>,
	) {
		if !self.Jobs.contains_key(&Job_ID) {
			return;
		}

		match Outcome {
			Operation_Outcome::Completed(Task_Result::Embedded(Summary)) => {
				self.Counters.Stages_Completed += 1;

				if let Some(Job) = self.Jobs.get_mut(&Job_ID) {
					Job.Embedded = Some(Summary);
				}

				self.Finalize_Job(Job_ID, out);
			},

			Operation_Outcome::Completed(_) => {
				self.Counters.Stages_Failed += 1;

				self.Abort_Job(
					Job_ID,
					Record_Kind::Failed,
					String::from(
						"embedded asset stage returned an unexpected result",
					),
					out,
				);
			},

			Operation_Outcome::Failed(Message)
			| Operation_Outcome::Degraded(Message) => {
				self.Counters.Stages_Failed += 1;

				self.Abort_Job(Job_ID, Record_Kind::Failed, Message, out);
			},

			Operation_Outcome::Cancelled => {
				self.Counters.Stages_Failed += 1;

				self.Abort_Job(
					Job_ID,
					Record_Kind::Cancelled,
					String::from("embedded asset stage was cancelled"),
					out,
				);
			},

			Operation_Outcome::TimedOut => {
				self.Counters.Stages_Failed += 1;

				self.Abort_Job(
					Job_ID,
					Record_Kind::Timed_Out,
					format!(
						"embedded asset stage exceeded the {:?} deadline",
						self.Options.Timeout
					),
					out,
				);
			},
		}
	}
}

use ::Reactor::{
	Actor::Outbox,
	Outcome as Operation_Outcome,
};

use crate::Tauri::Asset_Proactor::Protocol::Event::Enum as Event;
use crate::Tauri::Asset_Proactor::Session::Task_Result::Enum as Task_Result;
use crate::Tauri::Asset_Proactor::Vocabulary::Record_Kind::Enum as Record_Kind;
