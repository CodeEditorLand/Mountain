//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::Reactor::MarkersReactor: MarkersReactor

/// Typed reactor that solely owns the marker-related state.
///
/// The state starts as the snapshot handed over at spawn time. Afterwards
/// this actor is the only writer: every command mutates the owned snapshot,
/// publishes a new immutable `Arc<Snapshot>` through `Reactor::Latest`, then
/// replies so a writer that awaits the reply can immediately observe it.
pub struct MarkersReactor {
	/// The marker state owned by this actor.
	State: Snapshot,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<Snapshot>>,
}

impl MarkersReactor {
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

impl Reactor for MarkersReactor {
	type Command = Command;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::AddOrUpdateCustomDocument { id, document, reply } => {
				self.State.ActiveCustomDocuments.insert(id, Arc::new(document));

				self.Publish();

				let _ = reply.send(());
			},

			Command::RemoveCustomDocument { id, reply } => {
				self.State.ActiveCustomDocuments.remove(&id);

				self.Publish();

				let _ = reply.send(());
			},

			Command::AddOrUpdateStatusBarItem { id, item, reply } => {
				self.State.ActiveStatusBarItems.insert(id, Arc::new(item));

				self.Publish();

				let _ = reply.send(());
			},

			Command::RemoveStatusBarItem { id, reply } => {
				self.State.ActiveStatusBarItems.remove(&id);

				self.Publish();

				let _ = reply.send(());
			},
		}
	}
}

use std::sync::Arc;

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;

use super::{Command::Command, Snapshot::Snapshot};
