//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::Reactor::TreeViewsReactor: TreeViewsReactor

/// Typed reactor that solely owns the active tree views table.
///
/// The table starts as the snapshot handed over at spawn time. Afterwards this
/// actor is the only writer: every command mutates the owned table, publishes
/// a new immutable snapshot through `Reactor::Latest`, then replies so a
/// writer that awaits the reply can immediately observe it.
pub struct TreeViewsReactor {
	/// The active tree views table owned by this actor.
	ActiveTreeViews: SnapshotMap,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<SnapshotMap>>,
}

impl TreeViewsReactor {
	/// Creates a reactor owning the rows of `Initial` and publishing snapshots
	/// to `Snapshot`.
	pub fn new(
		Initial: Arc<SnapshotMap>,

		Snapshot: Latest<Arc<SnapshotMap>>,
	) -> Self {
		Self { ActiveTreeViews: (*Initial).clone(), Snapshot }
	}

	/// Publishes a fresh immutable snapshot of the owned table.
	fn Publish(&self) {
		self.Snapshot.publish(Arc::new(self.ActiveTreeViews.clone()));
	}
}

impl Reactor for TreeViewsReactor {
	type Command = Command;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::AddOrUpdate { id, tree_view, reply } => {
				let _ = self.ActiveTreeViews.insert(id, Arc::new(tree_view));

				self.Publish();

				let _ = reply.send(());
			},

			Command::Remove { id, reply } => {
				let _ = self.ActiveTreeViews.remove(&id);

				self.Publish();

				let _ = reply.send(());
			},

			Command::Clear { reply } => {
				self.ActiveTreeViews.clear();

				self.Publish();

				let _ = reply.send(());
			},

			Command::SetVisible { id, visible, reply } => {
				let Applied = match self.ActiveTreeViews.get_mut(&id) {
					Some(Entry) => {
						Arc::make_mut(Entry).IsVisible = visible;

						true
					},

					None => false,
				};

				if Applied {
					self.Publish();
				}

				let _ = reply.send(());
			},

			Command::Update { id, update, reply } => {
				let Applied = match self.ActiveTreeViews.get_mut(&id) {
					Some(Entry) => {
						update(id.as_str(), Arc::make_mut(Entry));

						true
					},

					None => false,
				};

				if Applied {
					self.Publish();
				}

				let _ = reply.send(Applied);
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
