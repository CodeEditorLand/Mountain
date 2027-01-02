//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner::Completion::On_Plan_Settled: fold one settled plan operation into its job

impl super::super::Struct {
	/// Fold one settled plan operation into its job.
	pub(in crate::Tauri::Asset_Proactor::Session::Owner) fn On_Plan_Settled(
		&mut self,

		Job_ID: u64,

		Op: RequestKey,

		Outcome: Operation_Outcome<Task_Result, String>,

		out: &mut Outbox<Event>,
	) {
		if !self.Jobs.contains_key(&Job_ID) {
			self.Stale(Op, out);

			return;
		}

		let Some(Job) = self.Jobs.get(&Job_ID) else {
			return;
		};

		if Job.Cancelling || Job.First_Failure.is_some() {
			// The job was cancelled or failed while its plan was in flight:
			// discard the plan and settle once no copy remains in flight.
			let (Kind, Message) = Job.First_Failure.clone().unwrap_or((
				Record_Kind::Cancelled,
				String::from("asset job was cancelled"),
			));

			if matches!(Outcome, Operation_Outcome::Completed(_)) {
				self.Counters.Stages_Completed += 1;
			} else {
				self.Counters.Stages_Failed += 1;
			}

			self.Abort_Job(Job_ID, Kind, Message, out);

			return;
		}

		match Outcome {
			Operation_Outcome::Completed(Task_Result::Planned(
				Plan::Skipped(Reason),
			)) => {
				self.Counters.Stages_Completed += 1;

				if let Some(Job) = self.Jobs.get_mut(&Job_ID) {
					Job.Skipped = Some(Reason);

					Job.Phase = Phase::Settled;
				}

				self.Finalize_Job(Job_ID, out);
			},

			Operation_Outcome::Completed(Task_Result::Planned(
				Plan::Ready(Ready),
			)) => {
				self.Counters.Stages_Completed += 1;

				if Ready.Files.len() > self.Options.Max_Files {
					self.Abort_Job(
						Job_ID,
						Record_Kind::Failed,
						format!(
							"asset plan has {} files, above the {} file bound",
							Ready.Files.len(),
							self.Options.Max_Files
						),
						out,
					);

					return;
				}

				let Total = Ready.Files.len();

				let Bytes = Ready.Total_Bytes;

				if let Some(Job) = self.Jobs.get_mut(&Job_ID) {
					Job.Target = Ready.Target;

					Job.Total_Files = Total;

					Job.Pending = Ready.Files.into_iter().enumerate().collect();

					Job.Phase = Phase::Copying;
				}

				self.Counters.Files_Planned += Total as u64;

				let Some((Base, Mode)) = self
					.Jobs
					.get(&Job_ID)
					.map(|Job| (Job.Base.clone(), Job.Mode))
				else {
					return;
				};

				out.push(Event::Planned {
					Job: Job_ID,
					Op,
					Files: Total,
					Bytes,
				});

				out.push(Event::Started {
					Job: Job_ID,

					Base,

					Mode,

					Files: Total,
				});

				self.Publish();

				if Total == 0 {
					self.Finish_Files(Job_ID, out);
				} else {
					self.Job_Order.push_back(Job_ID);
				}
			},

			Operation_Outcome::Completed(_) => {
				self.Counters.Stages_Failed += 1;

				self.Abort_Job(
					Job_ID,
					Record_Kind::Failed,
					String::from("asset plan returned an unexpected result"),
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
					String::from("asset plan was cancelled"),
					out,
				);
			},

			Operation_Outcome::TimedOut => {
				self.Counters.Stages_Failed += 1;

				self.Abort_Job(
					Job_ID,
					Record_Kind::Timed_Out,
					format!(
						"asset plan exceeded the {:?} deadline",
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
	RequestKey,
};

use crate::Tauri::Asset_Plan::Plan;
use crate::Tauri::Asset_Proactor::Protocol::Event::Enum as Event;
use crate::Tauri::Asset_Proactor::Session::Task_Result::Enum as Task_Result;
use crate::Tauri::Asset_Proactor::Vocabulary::{
	Phase::Enum as Phase,
	Record_Kind::Enum as Record_Kind,
};
