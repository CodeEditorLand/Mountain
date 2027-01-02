//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::Reactor::ScannedExtensionsReactor: ScannedExtensionsReactor

/// Typed reactor that solely owns the scanned-extension table.
///
/// The table starts as the snapshot handed over at spawn time. Afterwards this
/// actor is the only writer: every command mutates the owned table, publishes
/// a new immutable snapshot through `Reactor::Latest`, then replies so a writer
/// that awaits the reply can immediately observe it.
pub struct ScannedExtensionsReactor {
	/// The scanned-extension table owned by this actor, keyed by identifier.
	Extensions: SnapshotMap,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<SnapshotMap>>,
}

impl ScannedExtensionsReactor {
	/// Creates a reactor owning the extensions of `Initial` and publishing
	/// snapshots to `Snapshot`.
	pub fn new(
		Initial: Arc<SnapshotMap>,

		Snapshot: Latest<Arc<SnapshotMap>>,
	) -> Self {
		Self { Extensions: (*Initial).clone(), Snapshot }
	}

	/// Publishes a fresh immutable snapshot of the owned table.
	fn Publish(&self) {
		self.Snapshot.publish(Arc::new(self.Extensions.clone()));
	}
}

impl Reactor for ScannedExtensionsReactor {
	type Command = Command;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::AddOrUpdate { identifier, extension, reply } => {
				let _ = self.Extensions.insert(identifier, Arc::new(extension));

				self.Publish();

				let _ = reply.send(());
			},

			Command::Remove { identifier, reply } => {
				let _ = self.Extensions.remove(&identifier);

				self.Publish();

				let _ = reply.send(());
			},

			Command::Clear { reply } => {
				self.Extensions.clear();

				self.Publish();

				let _ = reply.send(());
			},

			Command::SetAll { extensions, reply } => {
				// Replacing the whole map matches the default `SetAll`, which
				// removes every existing key and then inserts the new entries:
				// the final key set is exactly `extensions`.
				self.Extensions = extensions
					.into_iter()
					.map(|(Identifier, Extension)| {
						(Identifier, Arc::new(Extension))
					})
					.collect();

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
	Command::Command,
	Snapshot::ReactorSnapshotTypeType as SnapshotMap,
};
