//! # LibraryMountain::ApplicationState::State::TestProviderState::Reactor::TestProviderReactor: TestProviderReactor

/// Typed reactor that solely owns the test-provider state.
///
/// The state starts as the snapshot handed over at spawn time. Afterwards
/// this actor is the only writer: every command mutates the owned snapshot,
/// publishes a new immutable `Arc<Snapshot>` through `Reactor::Latest`, then
/// replies so a writer that awaits the reply can immediately observe it.
pub struct TestProviderReactor {
	/// The test-provider state owned by this actor.
	State: Snapshot,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<Snapshot>>,
}

impl TestProviderReactor {
	/// Creates a reactor owning `Initial` and publishing snapshots to
	/// `Snapshot`.
	pub fn new(
		Initial: Arc<Snapshot>,

		Snapshot: Latest<Arc<Snapshot>>,
	) -> Self {
		Self { State: (*Initial).clone(), Snapshot }
	}

	/// Publishes a fresh immutable snapshot of the owned state.
	fn Publish(&self) { self.Snapshot.publish(Arc::new(self.State.clone())); }
}

impl Reactor for TestProviderReactor {
	type Command = Command;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::InsertController { ControllerID, Controller, reply } => {
				self.State.Controllers.insert(ControllerID, Controller);

				self.Publish();

				let _ = reply.send(());
			},

			Command::RemoveController { ControllerID, reply } => {
				self.State.Controllers.remove(&ControllerID);

				self.Publish();

				let _ = reply.send(());
			},

			Command::UnregisterController { ControllerID, reply } => {
				self.State.Controllers.remove(&ControllerID);

				self.State.ActiveRuns =
					std::mem::take(&mut self.State.ActiveRuns)
						.into_iter()
						.filter(|(_, Run)| {
							Run.ControllerIdentifier != ControllerID
						})
						.collect();

				self.Publish();

				let _ = reply.send(());
			},

			Command::InsertRun { RunIdentifier, Run, reply } => {
				self.State.ActiveRuns.insert(RunIdentifier, Run);

				self.Publish();

				let _ = reply.send(());
			},

			Command::RemoveRun { RunIdentifier, reply } => {
				self.State.ActiveRuns.remove(&RunIdentifier);

				self.Publish();

				let _ = reply.send(());
			},

			Command::UpdateRunStatus { RunIdentifier, Status, reply } => {
				let Updated =
					match self.State.ActiveRuns.get_mut(&RunIdentifier) {
						Some(TestRunRecord) => {
							TestRunRecord.Status = Status;

							true
						},

						None => false,
					};

				if Updated {
					self.Publish();
				}

				let _ = reply.send(Updated);
			},

			Command::StoreTestResults { RunIdentifier, Results, reply } => {
				let Stored = match self.State.ActiveRuns.get_mut(&RunIdentifier)
				{
					Some(TestRunRecord) => {
						for Result in Results {
							TestRunRecord
								.Results
								.insert(Result.TestIdentifier.clone(), Result);
						}

						true
					},

					None => false,
				};

				if Stored {
					self.Publish();
				}

				let _ = reply.send(Stored);
			},
		}
	}
}

use std::sync::Arc;

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;

use super::{Command::Command, Snapshot::Snapshot};
