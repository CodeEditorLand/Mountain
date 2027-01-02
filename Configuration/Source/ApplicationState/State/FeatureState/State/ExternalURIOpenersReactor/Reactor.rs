//! # LibraryMountain::ApplicationState::State::FeatureState::State::ExternalURIOpenersReactor::Reactor: ExternalURIOpenersReactor

/// Typed reactor that solely owns the legacy external URI opener mirror.
///
/// The map starts as the snapshot handed over at spawn time. Afterwards this
/// actor is the only writer: every command mutates the owned snapshot,
/// publishes a new immutable `Arc<Snapshot>` through `Reactor::Latest`, then
/// replies so a writer that awaits the reply can immediately observe it.
pub struct ExternalURIOpenersReactor {
	/// The opener mirror owned by this actor.
	State: Snapshot,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<Snapshot>>,
}

impl ExternalURIOpenersReactor {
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

impl Reactor for ExternalURIOpenersReactor {
	type Command = Command;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::Insert { scheme, registration, reply } => {
				self.State.ExternalURIOpeners.insert(scheme, registration);

				self.Publish();

				let _ = reply.send(());
			},

			Command::Remove { scheme, reply } => {
				let Removed = self.State.ExternalURIOpeners.remove(&scheme);

				self.Publish();

				let _ = reply.send(Removed);
			},

			Command::RemoveByOpenerID { opener_id, reply } => {
				let StaleSchemes: Vec<String> = self
					.State
					.ExternalURIOpeners
					.iter()
					.filter(|(_, Registration)| {
						Registration.OpenerID == opener_id
					})
					.map(|(Scheme, _)| Scheme.clone())
					.collect();

				for Scheme in &StaleSchemes {
					self.State.ExternalURIOpeners.remove(Scheme);
				}

				self.Publish();

				let _ = reply.send(StaleSchemes);
			},

			Command::Clear { reply } => {
				let Removed = self.State.ExternalURIOpeners.len();

				self.State.ExternalURIOpeners.clear();

				self.Publish();

				let _ = reply.send(Removed);
			},
		}
	}
}

use std::sync::Arc;

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;

use super::{Command::Command, Snapshot::Snapshot};
