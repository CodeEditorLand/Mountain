//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::EntryReactor: EntryReactor

/// Typed reactor that solely owns the per-URI decoration entries.
///
/// The entries start as the snapshot handed over at spawn time. Afterwards
/// this actor is the only writer: every command mutates the owned map,
/// publishes a new immutable snapshot through `Reactor::Latest`, then replies
/// so a writer that awaits the reply can immediately observe it.
pub struct EntryReactor {
	/// The decoration entries owned by this actor.
	Entries: SnapshotMap,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<SnapshotMap>>,
}

impl EntryReactor {
	/// Creates a reactor owning the entries of `Initial` and publishing
	/// snapshots to `Snapshot`.
	pub fn new(
		Initial: Arc<SnapshotMap>,

		Snapshot: Latest<Arc<SnapshotMap>>,
	) -> Self {
		Self { Entries: (*Initial).clone(), Snapshot }
	}

	/// Publishes a fresh immutable snapshot of the owned entries.
	fn Publish(&self) { self.Snapshot.publish(Arc::new(self.Entries.clone())); }
}

impl Reactor for EntryReactor {
	type Command = Command;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::SetDecoration { uri, decoration, reply } => {
				let _ = self.Entries.insert(uri, decoration);

				// Publish the immutable snapshot before acknowledging so a
				// writer that awaits the reply can immediately observe it.
				self.Publish();

				let _ = reply.send(());
			},

			Command::ClearDecoration { uri, reply } => {
				let _ = self.Entries.remove(&uri);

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

use super::{
	EntryCommand::Command,
	EntrySnapshot::ReactorEntrySnapshot as SnapshotMap,
};
