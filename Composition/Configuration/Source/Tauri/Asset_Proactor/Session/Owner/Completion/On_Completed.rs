//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner::Completion::On_Completed: react to one settled Operations entry

impl super::super::Struct {
	/// React to one settled `Operations` entry.
	pub(in crate::Tauri::Asset_Proactor::Session::Owner) fn On_Completed(
		&mut self,

		Op: RequestKey,

		Outcome: Operation_Outcome<Task_Result, String>,

		out: &mut Outbox<Event>,
	) {
		let Some(Flight) = self.Flights.remove(&Op) else {
			self.Stale(Op, out);

			return;
		};

		if Flight.Generation != self.Generation {
			self.Stale(Op, out);

			return;
		}

		match Flight.Kind {
			Flight_Kind::Plan_Only { Reply } => {
				match Outcome {
					Operation_Outcome::Completed(Task_Result::Planned(
						Plan,
					)) => {
						self.Counters.Stages_Completed += 1;

						let _ = Reply.send(Ok(Plan));
					},

					Operation_Outcome::Completed(_) => {
						self.Counters.Stages_Failed += 1;

						let _ = Reply.send(Err(Failure::Refused(
							Record_Kind::Failed,
							String::from(
								"asset plan returned an unexpected result",
							),
						)));
					},

					Operation_Outcome::Failed(Message)
					| Operation_Outcome::Degraded(Message) => {
						self.Counters.Stages_Failed += 1;

						let _ = Reply.send(Err(Failure::Refused(
							Record_Kind::Failed,
							Message,
						)));
					},

					Operation_Outcome::Cancelled => {
						self.Counters.Stages_Failed += 1;

						let _ = Reply.send(Err(Failure::Refused(
							Record_Kind::Cancelled,
							String::from("asset plan was cancelled"),
						)));
					},

					Operation_Outcome::TimedOut => {
						self.Counters.Stages_Failed += 1;

						let _ = Reply.send(Err(Failure::Refused(
							Record_Kind::Timed_Out,
							format!(
								"asset plan exceeded the {:?} deadline",
								self.Options.Timeout
							),
						)));
					},
				}

				self.Publish();
			},

			Flight_Kind::Job_Plan { Job } => {
				self.On_Plan_Settled(Job, Op, Outcome, out);
			},

			Flight_Kind::Job_File {
				Job,

				Index,

				Destination,

				Source,

				Bytes,
			} => {
				self.On_File_Settled(
					Job,
					Op,
					Index,
					Destination,
					Source,
					Bytes,
					Outcome,
					out,
				);
			},

			Flight_Kind::Job_Embed { Job } => {
				self.On_Embed_Settled(Job, Outcome, out);
			},
		}

		self.Dispatch(out);
	}
}

use ::Reactor::{
	Actor::Outbox,
	Outcome as Operation_Outcome,
	RequestKey,
};

use crate::Tauri::Asset_Proactor::Outcome::Failure::Struct as Failure;
use crate::Tauri::Asset_Proactor::Protocol::Event::Enum as Event;
use crate::Tauri::Asset_Proactor::Session::{
	Flight_Kind::Enum as Flight_Kind,
	Task_Result::Enum as Task_Result,
};
use crate::Tauri::Asset_Proactor::Vocabulary::Record_Kind::Enum as Record_Kind;
