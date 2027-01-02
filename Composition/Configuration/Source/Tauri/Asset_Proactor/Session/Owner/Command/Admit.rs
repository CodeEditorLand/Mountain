//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner::Command::Admit: admit one job or join the live job with the same key

impl super::super::Struct {
	/// Admit one job (or join the live job with the same key), or refuse it
	/// explicitly when a bound is reached.
	pub(in crate::Tauri::Asset_Proactor::Session::Owner) fn Admit(
		&mut self,

		Base: PathBuf,

		Mode: Mode,

		Reply: Start_Reply,

		out: &mut Outbox<Event>,
	) {
		if self.Closed {
			Reply.Refuse(Failure::Refused(
				Record_Kind::Rejected,
				String::from("asset proactor is shut down"),
			));

			return;
		}

		if let Some(Job) = self.Jobs.values_mut().find(|Each| {
			Each.Base == Base
				&& Each.Mode == Mode
				&& !Each.Cancelling
				&& Each.First_Failure.is_none()
		}) {
			let Job_ID = Job.ID;

			self.Counters.Coalesced += 1;

			out.push(Event::Coalesced {
				Job: Job_ID,
				Base: Base.clone(),
				Mode,
			});

			match Reply {
				Start_Reply::Wait(Tx) => {
					Job.Waiters.push(Tx);
				},

				Start_Reply::Detached(Tx) => {
					let _ = Tx.send(Ok(Job_ID));
				},
			}

			self.Publish();

			return;
		}

		if self.Jobs.len() >= self.Options.Max_Jobs {
			self.Counters.Rejected += 1;

			out.push(Event::Rejected { Base: Base.clone(), Mode });

			self.Publish();

			Reply.Refuse(Failure::Refused(
				Record_Kind::Rejected,
				format!(
					"asset proactor is at capacity ({} jobs in flight); retry \
					 later",
					self.Options.Max_Jobs
				),
			));

			return;
		}

		let Stage_In_Flight = self
			.Flights
			.values()
			.filter(|Each| Each.Lane == Lane::Stage)
			.count();

		if Stage_In_Flight >= self.Options.Stage_Workers {
			self.Counters.Rejected += 1;

			out.push(Event::Rejected { Base: Base.clone(), Mode });

			self.Publish();

			Reply.Refuse(Failure::Refused(
				Record_Kind::Rejected,
				format!(
					"asset proactor lane {} is at capacity ({} in flight); \
					 retry later",
					Lane::Stage.As_Str(),
					self.Options.Stage_Workers
				),
			));

			return;
		}

		let Some(Operations) = self.Operations.clone() else {
			self.Counters.Rejected += 1;

			out.push(Event::Rejected { Base, Mode });

			self.Publish();

			Reply.Refuse(Failure::Refused(
				Record_Kind::Rejected,
				String::from("asset proactor is shut down"),
			));

			return;
		};

		let Task_Base = Base.clone();

		let Future = async move {
			Hosted::Execution::Spawn::Blocking(
				Hosted::Execution::Lane::ExecutionLane::Background,
				move || -> Result<Task_Result, String> {
					Plan::Of(&Task_Base).map(Task_Result::Planned)
				},
			)
			.await
			.await
			.map_err(|Why| format!("asset plan worker failed: {Why}"))?
		};

		let Generation = self.Generation;

		match Operations.try_submit_timeout(Future, self.Options.Timeout) {
			Ok(Handle) => {
				let Op = Handle.key();

				Handle.detach();

				let Job_ID = self.Next_Job;

				self.Next_Job += 1;

				let (Waiters, Detached) = match Reply {
					Start_Reply::Wait(Tx) => (vec![Tx], None),

					Start_Reply::Detached(Tx) => (Vec::new(), Some(Tx)),
				};

				self.Jobs.insert(
					Job_ID,
					Job {
						ID: Job_ID,

						Generation,

						Base: Base.clone(),

						Mode,

						Target: PathBuf::new(),

						Phase: Phase::Planning,

						Pending: VecDeque::new(),

						Files: Vec::new(),

						Total_Files: 0,

						In_Flight_Files: 0,

						Copied: 0,

						Skipped_Unchanged: 0,

						Failed: 0,

						Cancelled: 0,

						Timed_Out: 0,

						Abandoned: 0,

						Bytes_Copied: 0,

						Bytes_Skipped: 0,

						First_Failure: None,

						Embedded: None,

						Skipped: None,

						Stage_Submitted: false,

						Cancelling: false,

						Waiters,
					},
				);

				self.Flights.insert(
					Op,
					Flight {
						Kind: Flight_Kind::Job_Plan { Job: Job_ID },

						Generation,

						Lane: Lane::Stage,
					},
				);

				self.Counters.Jobs_Submitted += 1;

				self.Counters.Stages_Submitted += 1;

				if let Some(Tx) = Detached {
					let _ = Tx.send(Ok(Job_ID));
				}

				self.Publish();
			},

			Err(_) => {
				self.Counters.Rejected += 1;

				out.push(Event::Rejected { Base, Mode });

				self.Publish();

				Reply.Refuse(Failure::Refused(
					Record_Kind::Rejected,
					String::from("asset proactor is at capacity; retry later"),
				));
			},
		}
	}
}

use std::{
	collections::VecDeque,
	path::PathBuf,
};

use ::Reactor::Actor::Outbox;

use crate::Tauri::Asset_Plan::Plan;
use crate::Tauri::Asset_Proactor::Outcome::Failure::Struct as Failure;
use crate::Tauri::Asset_Proactor::Protocol::Event::Enum as Event;
use crate::Tauri::Asset_Proactor::Session::{
	Flight::Struct as Flight,
	Flight_Kind::Enum as Flight_Kind,
	Job::Struct as Job,
	Start_Reply::Enum as Start_Reply,
	Task_Result::Enum as Task_Result,
};
use crate::Tauri::Asset_Proactor::Vocabulary::{
	Lane::Enum as Lane,
	Mode::Enum as Mode,
	Phase::Enum as Phase,
	Record_Kind::Enum as Record_Kind,
};
