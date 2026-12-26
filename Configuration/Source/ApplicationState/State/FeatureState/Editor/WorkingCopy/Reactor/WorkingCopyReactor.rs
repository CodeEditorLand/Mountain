//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::Reactor::WorkingCopyReactor: WorkingCopyReactor

use std::{collections::HashSet, sync::Arc};

use ::Reactor::{
	Actor::{Outbox, Reactor},
	Latest,
};

use super::Command::Command;

/// Typed reactor that solely owns the set of dirty document URIs.
///
/// The set starts as the snapshot handed over at spawn time. Afterwards this
/// actor is the only writer: every command mutates the owned set, publishes a
/// new immutable `Arc<HashSet<String>>` snapshot to the shared `Latest` before
/// replying, so readers observe immutable snapshots and never block on a
/// mutex.
pub struct WorkingCopyReactor {

	/// The dirty-URI set owned by this actor.
	DirtyURIs:HashSet<String>,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot:Latest<Arc<HashSet<String>>>,
}

impl WorkingCopyReactor {

	/// Creates a reactor owning `Initial` and publishing snapshots to
	/// `Snapshot`.
	pub fn new(
		Initial:Arc<HashSet<String>>,

		Snapshot:Latest<Arc<HashSet<String>>>,
	) -> Self {
		Self { DirtyURIs:(*Initial).clone(), Snapshot }
	}

	/// Publishes a fresh immutable set built from the actor-owned entries.
	fn Publish(&self) {
		self.Snapshot.publish(Arc::new(self.DirtyURIs.clone()));
	}
}

impl Reactor for WorkingCopyReactor {

	type Command = Command;

	type Event = ();

	fn handle(&mut self, command:Self::Command, _out:&mut Outbox<Self::Event>) {
		match command {
			Command::SetDirty { uri, dirty, reply } => {
				if dirty {
					self.DirtyURIs.insert(uri);
				} else {
					self.DirtyURIs.remove(&uri);
				}

				// Publish the immutable snapshot before acknowledging so a
				// writer that awaits the reply can immediately observe it.
				self.Publish();

				let _ = reply.send(());
			},
		}
	}
}
