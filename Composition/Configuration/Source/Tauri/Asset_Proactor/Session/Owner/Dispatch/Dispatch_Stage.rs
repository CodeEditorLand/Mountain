//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner::Dispatch::Dispatch_Stage: fill the stage lane with jobs awaiting the embed stage

impl super::super::Struct {
	/// Fill the stage lane with jobs awaiting the embed stage.
	pub(in crate::Tauri::Asset_Proactor::Session::Owner) fn Dispatch_Stage(&mut self, out: &mut Outbox<Event>) {
		loop {
			if self.Closed {
				break;
			}

			let Stage_In_Flight = self
				.Flights
				.values()
				.filter(|Each| Each.Lane == Lane::Stage)
				.count();

			if Stage_In_Flight >= self.Options.Stage_Workers {
				break;
			}

			let mut Next: Option<(u64, PathBuf, u64)> = None;

			for (Job_ID, Job) in &self.Jobs {
				if Job.Phase != Phase::Embedding
					|| Job.Stage_Submitted
					|| Job.First_Failure.is_some()
					|| Job.Cancelling
				{
					continue;
				}

				if Next.as_ref().map_or(true, |(ID, ..)| *Job_ID < *ID) {
					Next = Some((*Job_ID, Job.Base.clone(), Job.Generation));
				}
			}

			let Some((Job_ID, Base, Generation)) = Next else {
				break;
			};

			let Some(Operations) = self.Operations.clone() else {
				self.Abort_Job(
					Job_ID,
					Record_Kind::Failed,
					String::from("asset proactor is shut down"),
					out,
				);

				break;
			};

			let Future = async move {
				Hosted::Execution::Spawn::Blocking(
					Hosted::Execution::Lane::ExecutionLane::Background,
					move || -> Result<Task_Result, String> {
						match Embedded_Assets::Run(&Base) {
							Ok(Summary) => Ok(Task_Result::Embedded(Summary)),

							Err(Why) => Err(format!("embedded assets: {Why}")),
						}
					},
				)
				.await
				.await
				.map_err(|Why| format!("asset stage worker failed: {Why}"))?
			};

			match Operations.try_submit_timeout(Future, self.Options.Timeout) {
				Ok(Handle) => {
					let Op = Handle.key();

					Handle.detach();

					self.Flights.insert(
						Op,
						Flight {
							Kind: Flight_Kind::Job_Embed { Job: Job_ID },

							Generation,

							Lane: Lane::Stage,
						},
					);

					if let Some(Job) = self.Jobs.get_mut(&Job_ID) {
						Job.Stage_Submitted = true;
					}

					self.Counters.Stages_Submitted += 1;

					out.push(Event::Stage_Started {
						Job: Job_ID,

						Op,

						Embed: true,
					});

					self.Publish();
				},

				Err(_) => {
					self.Counters.Rejected += 1;

					self.Abort_Job(
						Job_ID,
						Record_Kind::Failed,
						String::from("asset proactor is at capacity"),
						out,
					);

					break;
				},
			}
		}
	}
}

use ::Reactor::Actor::Outbox;

use crate::Tauri::Embedded_Assets;
use crate::Tauri::Asset_Proactor::Protocol::Event::Enum as Event;
use crate::Tauri::Asset_Proactor::Session::{
	Flight::Struct as Flight,
	Flight_Kind::Enum as Flight_Kind,
	Task_Result::Enum as Task_Result,
};
use crate::Tauri::Asset_Proactor::Vocabulary::{
	Lane::Enum as Lane,
	Phase::Enum as Phase,
	Record_Kind::Enum as Record_Kind,
};
