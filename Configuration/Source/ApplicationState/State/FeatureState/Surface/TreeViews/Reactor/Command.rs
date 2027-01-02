//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::Reactor::Command: Command

/// Typed commands accepted by the tree views reactor.
pub enum Command {
	/// Inserts or replaces a tree view and publishes a new snapshot.
	AddOrUpdate {
		/// Tree view id.
		id: String,

		/// Complete tree view state to store.
		tree_view: TreeViewStateDTO,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes a tree view when present.
	Remove {
		/// Tree view id.
		id: String,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Drops every active tree view.
	Clear {
		/// Completes after the empty snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Sets the visibility flag of an existing tree view.
	SetVisible {
		/// Tree view id.
		id: String,

		/// New visibility value.
		visible: bool,

		/// Completes after the new snapshot has been published (or after the
		/// absent-id no-op).
		reply: oneshot::Sender<()>,
	},

	/// Applies a caller-supplied mutation to an existing tree view.
	Update {
		/// Tree view id.
		id: String,

		/// Mutation applied inside the actor, mirroring `BBTreeMap::update`.
		update: Box<dyn FnOnce(&str, &mut TreeViewStateDTO) + Send + 'static>,

		/// Reports whether the view existed; `false` is a no-op.
		reply: oneshot::Sender<bool>,
	},
}

use tokio::sync::oneshot;

use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::SurfaceTreeViewStateDTO as TreeViewStateDTO;
