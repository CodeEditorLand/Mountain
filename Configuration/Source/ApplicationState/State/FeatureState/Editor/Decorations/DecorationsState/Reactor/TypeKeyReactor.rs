//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::TypeKeyReactor: TypeKeyReactor

use std::sync::Arc;

use ::Reactor::{
	Actor::{Outbox, Reactor},
	Latest,
};
use bbtree::unsync::BBTreeSet;

use super::{TypeKeyCommand::Command, TypeKeySnapshot::Type as SnapshotSet};

/// Typed reactor that solely owns the set of known decoration type keys.
///
/// The set starts as the snapshot handed over at spawn time. Afterwards this
/// actor is the only writer: every command mutates the owned set, publishes a
/// new immutable snapshot through `Reactor::Latest`, then replies so a writer
/// that awaits the reply can immediately observe it.
pub struct TypeKeyReactor {
	/// The known type keys owned by this actor.
	KnownTypeKeys:BBTreeSet<String>,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot:Latest<Arc<SnapshotSet>>,
}

impl TypeKeyReactor {
	/// Creates a reactor owning the keys of `Initial` and publishing snapshots
	/// to `Snapshot`.
	pub fn new(
		Initial:Arc<SnapshotSet>,

		Snapshot:Latest<Arc<SnapshotSet>>,
	) -> Self {
		Self { KnownTypeKeys:(*Initial).clone(), Snapshot }
	}

	/// Publishes a fresh immutable snapshot of the owned type keys.
	fn Publish(&self) {
		self.Snapshot.publish(Arc::new(self.KnownTypeKeys.clone()));
	}
}

impl Reactor for TypeKeyReactor {
	type Command = Command;

	type Event = ();

	fn handle(&mut self, command:Self::Command, _out:&mut Outbox<Self::Event>) {
		match command {
			Command::RegisterTypeKey { key, reply } => {
				let Registered = match self.KnownTypeKeys.contains(&key) {
					true => false,

					false => {
						self.KnownTypeKeys.insert(key);

						true
					},
				};

				// Publish the immutable snapshot before acknowledging so a
				// writer that awaits the reply can immediately observe it.
				self.Publish();

				let _ = reply.send(Registered);
			},
		}
	}
}
