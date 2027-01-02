//! # LibraryMountain::ApplicationState::State::FeatureState::State::LanguageProviderCancellations::Reactor: LanguageProviderCancellationsReactor

/// Typed reactor that solely owns the pending language-provider cancellations.
///
/// The map starts as the snapshot handed over at spawn time. Afterwards this
/// actor is the only writer: every command mutates the owned snapshot,
/// publishes a new immutable `Arc<Snapshot>` through `Reactor::Latest`, then
/// replies so a writer that awaits the reply can immediately observe it.
pub struct LanguageProviderCancellationsReactor {
	/// The cancellation map owned by this actor.
	State: Snapshot,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<Snapshot>>,
}

impl LanguageProviderCancellationsReactor {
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

impl Reactor for LanguageProviderCancellationsReactor {
	type Command = Command;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::Register { id, sender, reply } => {
				self.State.Cancellations.insert(id, sender);

				self.Publish();

				let _ = reply.send(());
			},

			Command::Take { id, reply } => {
				let Taken = self.State.Cancellations.remove(&id);

				self.Publish();

				let _ = reply.send(Taken);
			},
		}
	}
}

use std::sync::Arc;

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;

use super::{Command::Command, Snapshot::Snapshot};
