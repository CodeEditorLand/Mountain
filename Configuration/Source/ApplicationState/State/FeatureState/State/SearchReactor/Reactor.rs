//! # LibraryMountain::ApplicationState::State::FeatureState::State::SearchReactor::Reactor: SearchReactor

/// Typed reactor that solely owns the in-flight search auxiliary state.
///
/// The state starts as the snapshot handed over at spawn time. Afterwards this
/// actor is the only writer: every command mutates the owned snapshot,
/// publishes a new immutable `Arc<Snapshot>` through `Reactor::Latest`, then
/// replies so a writer that awaits the reply can immediately observe it.
pub struct SearchReactor {
	/// The search auxiliary state owned by this actor.
	State: Snapshot,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<Snapshot>>,
}

impl SearchReactor {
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

impl Reactor for SearchReactor {
	type Command = Command;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::NextID { reply } => {
				let SearchID = self.State.SearchIDCounter;

				self.State.SearchIDCounter = SearchID.wrapping_add(1);

				self.Publish();

				let _ = reply.send(SearchID);
			},

			Command::RegisterFlag { id, flag, reply } => {
				self.State.SearchCancellationFlags.insert(id, flag);

				self.Publish();

				let _ = reply.send(());
			},

			Command::RegisterActive { id, handle, reply } => {
				self.State.ActiveSearches.insert(id, handle);

				self.Publish();

				let _ = reply.send(());
			},

			Command::Finish { id, reply } => {
				self.State.ActiveSearches.remove(&id);

				self.State.SearchCancellationFlags.remove(&id);

				self.Publish();

				let _ = reply.send(());
			},

			Command::Cancel { id, reply } => {
				let mut Outcome = CancelOutcome::default();

				if let Some(Flag) = self.State.SearchCancellationFlags.get(&id)
				{
					let _ = Flag.Cancel();

					Outcome.FlagFound = true;
				}

				if let Some(Handle) = self.State.ActiveSearches.remove(&id) {
					Handle.abort();

					Outcome.AbortFound = true;
				}

				self.Publish();

				let _ = reply.send(Outcome);
			},
		}
	}
}

use std::sync::Arc;

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;

use super::{
	CancelOutcome::CancelOutcome,
	Command::Command,
	Snapshot::Snapshot,
};
