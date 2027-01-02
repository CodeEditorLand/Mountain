//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner::Dispatch::Dispatch_Copy: fill the copy lane from the round-robin job queue

impl super::super::Struct {
	/// Fill the copy lane from the round-robin job queue.
	pub(in crate::Tauri::Asset_Proactor::Session::Owner) fn Dispatch_Copy(&mut self, out: &mut Outbox<Event>) {
		loop {
			if self.Closed {
				break;
			}

			if self
				.Flights
				.values()
				.filter(|Each| Each.Lane == Lane::Copy)
				.count()
				>= self.Options.Copy_Workers
			{
				break;
			}

			let Some(Job_ID) = self.Job_Order.pop_front() else {
				break;
			};

			let Next = match self.Jobs.get_mut(&Job_ID) {
				Some(Job) => {
					if Job.First_Failure.is_some()
						|| Job.Phase != Phase::Copying
					{
						None
					} else {
						Job.Pending.pop_front().map(|(Index, File)| {
							(Index, File, Job.Target.clone(), Job.Generation)
						})
					}
				},

				None => None,
			};

			let Some((Index, File, Target, Generation)) = Next else {
				continue;
			};

			if self.Jobs.get(&Job_ID).is_some_and(|Job| !Job.Pending.is_empty())
			{
				self.Job_Order.push_back(Job_ID);
			}

			let Some(Operations) = self.Operations.clone() else {
				if let Some(Job) = self.Jobs.get_mut(&Job_ID) {
					Job.Pending.push_front((Index, File));
				}

				self.Abort_Job(
					Job_ID,
					Record_Kind::Failed,
					String::from("asset proactor is shut down"),
					out,
				);

				break;
			};

			let Destination = File.Destination.clone();

			let Source = File.Source.clone();

			let Bytes = File.Bytes;

			let Task_Source = Source.clone();

			let Task_Destination = Destination.clone();

			let Task_Target = Target.clone();

			let Future = async move {
				Hosted::Execution::Spawn::Blocking(
					Hosted::Execution::Lane::ExecutionLane::Background,
					move || -> Result<Task_Result, String> {
						match Copy_File(
							&Task_Source,
							&Task_Target.join(&Task_Destination),
							&Task_Target,
						) {
							Ok(Copy_Outcome::Copied { Bytes }) => {
								Ok(Task_Result::Copied(File_Record {
									Index: 0,

									Destination: Task_Destination,

									Source: Task_Source,

									Outcome: File_Outcome_Kind::Copied,

									Bytes,

									Message: None,
								}))
							},

							Ok(Copy_Outcome::Skipped { Bytes }) => {
								Ok(Task_Result::Copied(File_Record {
									Index: 0,

									Destination: Task_Destination,

									Source: Task_Source,

									Outcome:
										File_Outcome_Kind::Skipped_Unchanged,

									Bytes,

									Message: None,
								}))
							},

							Err(Error) => {
								Err(format!(
									"copy {} -> {}: {Error}",
									Task_Source.display(),
									Task_Destination
								))
							},
						}
					},
				)
				.await
				.await
				.map_err(|Why| format!("asset copy worker failed: {Why}"))?
			};

			match Operations.try_submit_timeout(Future, self.Options.Timeout) {
				Ok(Handle) => {
					let Op = Handle.key();

					Handle.detach();

					self.Flights.insert(
						Op,
						Flight {
							Kind: Flight_Kind::Job_File {
								Job: Job_ID,
								Index,
								Destination: Destination.clone(),
								Source: Source.clone(),
								Bytes,
							},

							Generation,

							Lane: Lane::Copy,
						},
					);

					self.Counters.Files_Submitted += 1;

					if let Some(Job) = self.Jobs.get_mut(&Job_ID) {
						Job.In_Flight_Files += 1;
					}

					self.Publish();
				},

				Err(_) => {
					if let Some(Job) = self.Jobs.get_mut(&Job_ID) {
						Job.Pending.push_front((Index, File));
					}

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

use crate::Tauri::Asset_Plan::{Copy_File, Copy_Outcome};
use crate::Tauri::Asset_Proactor::Outcome::File_Record::Struct as File_Record;
use crate::Tauri::Asset_Proactor::Protocol::Event::Enum as Event;
use crate::Tauri::Asset_Proactor::Session::{
	Flight::Struct as Flight,
	Flight_Kind::Enum as Flight_Kind,
	Task_Result::Enum as Task_Result,
};
use crate::Tauri::Asset_Proactor::Vocabulary::{
	File_Outcome_Kind::Enum as File_Outcome_Kind,
	Lane::Enum as Lane,
	Phase::Enum as Phase,
	Record_Kind::Enum as Record_Kind,
};
