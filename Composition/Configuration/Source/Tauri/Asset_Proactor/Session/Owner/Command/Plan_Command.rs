//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner::Command::Plan_Command: handle Command::Plan with one stage-lane plan operation

impl super::super::Struct {
	/// Handle `Command::Plan`: one stage-lane operation computing the pure
	/// plan.
	pub(in crate::Tauri::Asset_Proactor::Session::Owner) fn Plan_Command(
		&mut self,

		Base: PathBuf,

		Reply: oneshot::Sender<Result<Plan, Failure>>,

		out: &mut Outbox<Event>,
	) {
		if self.Closed {
			let _ = Reply.send(Err(Failure::Refused(
				Record_Kind::Rejected,
				String::from("asset proactor is shut down"),
			)));

			return;
		}

		let Stage_In_Flight = self
			.Flights
			.values()
			.filter(|Each| Each.Lane == Lane::Stage)
			.count();

		if Stage_In_Flight >= self.Options.Stage_Workers {
			self.Counters.Rejected += 1;

			out.push(Event::Rejected { Base: Base.clone(), Mode: Mode::Copy });

			self.Publish();

			let _ = Reply.send(Err(Failure::Refused(
				Record_Kind::Rejected,
				format!(
					"asset proactor lane {} is at capacity ({} in flight); \
					 retry later",
					Lane::Stage.As_Str(),
					self.Options.Stage_Workers
				),
			)));

			return;
		}

		let Some(Operations) = self.Operations.clone() else {
			self.Counters.Rejected += 1;

			out.push(Event::Rejected { Base: Base.clone(), Mode: Mode::Copy });

			self.Publish();

			let _ = Reply.send(Err(Failure::Refused(
				Record_Kind::Rejected,
				String::from("asset proactor is shut down"),
			)));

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

				self.Flights.insert(
					Op,
					Flight {
						Kind: Flight_Kind::Plan_Only { Reply },

						Generation,

						Lane: Lane::Stage,
					},
				);

				self.Counters.Stages_Submitted += 1;

				self.Publish();
			},

			Err(_) => {
				self.Counters.Rejected += 1;

				out.push(Event::Rejected { Base, Mode: Mode::Copy });

				self.Publish();

				let _ = Reply.send(Err(Failure::Refused(
					Record_Kind::Rejected,
					String::from("asset proactor is at capacity; retry later"),
				)));
			},
		}
	}
}

use std::path::PathBuf;

use ::Reactor::Actor::Outbox;
use tokio::sync::oneshot;

use crate::Tauri::Asset_Plan::Plan;
use crate::Tauri::Asset_Proactor::Outcome::Failure::Struct as Failure;
use crate::Tauri::Asset_Proactor::Protocol::Event::Enum as Event;
use crate::Tauri::Asset_Proactor::Session::{
	Flight::Struct as Flight,
	Flight_Kind::Enum as Flight_Kind,
	Task_Result::Enum as Task_Result,
};
use crate::Tauri::Asset_Proactor::Vocabulary::{
	Lane::Enum as Lane,
	Mode::Enum as Mode,
	Record_Kind::Enum as Record_Kind,
};
