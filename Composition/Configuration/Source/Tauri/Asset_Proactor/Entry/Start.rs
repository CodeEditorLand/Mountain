//! # MountainComposition::Tauri::Asset_Proactor::Entry::Start: spawn one asset materialization session on the current Tokio runtime

/// Spawn one asset materialization session on the current Tokio runtime.
///
/// `Sink` receives typed transition events in outbox order.
pub fn Fn(
	Options: Options,

	Sink: impl FnMut(Event) + Send + 'static,
) -> Handle {
	let Options = Options.Normalized();

	let View: Latest<Arc<Snapshot>> = Latest::new(Arc::new(Snapshot {
		Generation: 0,

		Closed: false,

		Jobs_In_Flight: 0,

		Files_In_Flight: 0,

		Copy_In_Flight: 0,

		Stage_In_Flight: 0,

		Pending_Files: 0,

		Progress: Vec::new(),

		Counters: Counters::default(),

		Ledger: Vec::new(),

		Ledger_Dropped: 0,

		Job_Ledger: Vec::new(),

		Job_Ledger_Dropped: 0,

		Runtime: None,
	}));

	let Slot: Actor_Slot = Arc::new(Mutex::new(None));

	let Slot_For_Sink = Arc::clone(&Slot);

	let (Operations, Forward_Task) =
		spawn_operations::<Task_Result, String, Forward, _>(
			Forward,
			Options.Completion_Capacity,
			Options.Copy_Workers + Options.Stage_Workers,
			move |Completion| {
				let Target = Slot_Lock(&Slot_For_Sink).clone();

				let Some(Actor) = Target else {
					return;
				};

				let Retry = Actor.clone();

				match Actor.try_send(Command::Completed(Completion)) {
					Ok(()) => {},

					Err(tokio::sync::mpsc::error::TrySendError::Full(
						Pending,
					)) => {
						// At most `Copy_Workers + Stage_Workers` completions
						// can need this bounded fallback: each in-flight
						// operation settles exactly once.
						let _ = Hosted::Execution::Spawn::Owned(
							Hosted::Execution::Lane::ExecutionLane::Background,
							async move {
								let _ = Retry.send(Pending).await;
							},
						);
					},

					Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) => {
					},
				}
			},
		);

	let (Actor, _Runner) = spawn(
		Owner {
			Options: Options.clone(),

			Operations: Some(Operations),

			Forward_Task: Some(Forward_Task),

			Actor_Slot: Arc::clone(&Slot),

			View: View.clone(),

			Flights: BBTreeMap::new(),

			Jobs: BBTreeMap::new(),

			Job_Order: VecDeque::new(),

			Next_Job: 1,

			Generation: 0,

			Ledger: Ring::new(Options.Ledger),

			Job_Ledger: Ring::new(Options.Job_Ledger),

			Counters: Counters::default(),

			Closed: false,
		},
		Options.Capacity,
		Sink,
	);

	*Slot_Lock(&Slot) = Some(Actor.clone());

	Handle { Inner: Arc::new(Handle_Inner { Actor, View }) }
}

use std::{
	collections::VecDeque,
	sync::{Arc, Mutex},
};

use bbtree::unsync::BBTreeMap;

use ::Reactor::{
	Actor::spawn,
	Latest,
	Ring,
	spawn_operations,
};

use crate::Tauri::Asset_Proactor::Handle::{
	Inner::Struct as Handle_Inner,
	Struct as Handle,
};
use crate::Tauri::Asset_Proactor::Protocol::{
	Command::Enum as Command,
	Event::Enum as Event,
};
use crate::Tauri::Asset_Proactor::Session::{
	Actor_Slot::Type as Actor_Slot,
	Forward::Struct as Forward,
	Owner::Struct as Owner,
	Slot_Lock::Fn as Slot_Lock,
	Task_Result::Enum as Task_Result,
};
use crate::Tauri::Asset_Proactor::View::{
	Counters::Struct as Counters,
	Options::Struct as Options,
	Snapshot::Struct as Snapshot,
};
