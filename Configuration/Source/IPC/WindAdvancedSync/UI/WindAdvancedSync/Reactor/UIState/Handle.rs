//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::UIState::Handle: Handle

/// Bounded capacity of the UI-state reactor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the UI-state reactor.
///
/// Clones share the latest-value snapshot and the lazily started actor handle.
/// The aggregate itself is never behind a blocking mutex: the actor owns it
/// once started and readers borrow the latest immutable
/// `Arc<UIStateSynchronization>`.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the UI-state aggregate.
	Snapshot: Latest<Arc<UIStateSynchronization>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,
}

impl Handle {
	/// Creates a handle whose snapshot is the default UI state: theme
	/// `"default"`, a 1x1 grid of 100x100 cells, zoom `1.0` with sidebar,
	/// panel and status bar visible.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `WindAdvancedSync::new`). The actor starts lazily on
	/// the first write.
	pub fn new() -> Self {
		Self::WithState(UIStateSynchronization {
			active_editor: None,

			cursor_positions: BBTreeMap::new(),

			layout: LayoutState {
				active_group: 0,

				editor_groups: Vec::new(),

				grid_layout: GridLayout {
					cell_height: 100,

					cell_width: 100,

					columns: 1,

					rows: 1,
				},
			},

			selection_ranges: BBTreeMap::new(),

			theme: "default".to_string(),

			view_state: ViewState {
				panel_visible: true,

				sidebar_visible: true,

				status_bar_visible: true,

				zoom_level: 1.0,
			},
		})
	}

	/// Creates a handle whose snapshot is `Initial`.
	///
	/// Does not spawn a task; the actor starts lazily on the first write.
	pub(crate) fn WithState(Initial: UIStateSynchronization) -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(Initial)),

			Actor: Arc::new(OnceCell::new()),
		}
	}

	/// Runs `Access` with the latest immutable snapshot.
	///
	/// No mutex is taken and the aggregate is not cloned; the closure borrows
	/// the snapshot directly for its duration.
	pub fn Read<R>(
		&self,

		Access: impl FnOnce(&UIStateSynchronization) -> R,
	) -> R {
		let Snapshot = self.Snapshot.borrow();

		Access({
			let Eliminated: &UIStateSynchronization = &**Snapshot;

			Eliminated
		})
	}

	/// Returns a cheap `Arc` clone of the latest snapshot.
	pub fn Snapshot(&self) -> Arc<UIStateSynchronization> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Replaces the UI state through the owning actor and awaits the reply
	/// sent after the new snapshot is published.
	pub(crate) async fn UpdateUIState(&self, State: UIStateSynchronization) {
		let _ = self
			.Request::<()>(|reply| {
				Command::UpdateUIState { state: State, reply }
			})
			.await;
	}

	/// Sends one typed command to the already-started (or starting) actor and
	/// awaits its typed reply. Returns `None` when the actor is no longer
	/// accepting commands.
	async fn Request<T>(
		&self,

		Build: impl FnOnce(oneshot::Sender<T>) -> Command,
	) -> Option<T> {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor.send(Build(Reply)).await.is_err() {
			dev_log!(
				"ipc",
				"warn: [WindAdvancedSync] UI state reactor is not accepting \
				 commands; write skipped"
			);

			return None;
		}

		Applied.await.ok()
	}

	/// Returns the UI-state actor handle, starting the actor on first use.
	async fn Actor(&self) -> &ReactorHandle<Command> {
		self.Actor
			.get_or_init(|| {
				async {
					// The actor's initial state is this handle's snapshot at
					// start time. The task is detached: it ends when every
					// `ReactorHandle` clone is dropped and the mailbox closes.
					let Initial = self.Snapshot();

					let (Actor, _Task) = spawn(
						UIStateReactor::new(Initial, self.Snapshot.clone()),
						CommandCapacity,
						|_Event: ()| {},
					);

					Actor
				}
			})
			.await
	}
}

use std::sync::Arc;

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use ::Reactor::Latest::Latest;
use tokio::sync::{OnceCell, oneshot};
use bbtree::unsync::BBTreeMap;

use super::{Command::Command, UIStateReactor::UIStateReactor};
use crate::{
	IPC::WindAdvancedSync::UI::{
		GridLayout::UIGridLayout as GridLayout,
		LayoutState::UILayoutState as LayoutState,
		UIStateSynchronization::UIUIStateSynchronization as UIStateSynchronization,
		ViewState::UIViewState as ViewState,
	},
	dev_log,
};
