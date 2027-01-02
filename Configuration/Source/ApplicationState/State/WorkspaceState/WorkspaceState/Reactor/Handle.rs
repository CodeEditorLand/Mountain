//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::Reactor::Handle: Handle

/// Bounded capacity of the workspace reactor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the workspace-state reactor.
///
/// Clones share the latest-value snapshot and the lazily started actor handle.
/// Workspace state itself is never behind a blocking mutex: the actor owns the
/// aggregate once started and readers borrow the latest immutable
/// `Arc<Snapshot>`.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the workspace aggregate.
	Snapshot: Latest<Arc<Snapshot>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,
}

impl Handle {
	/// Creates a handle whose snapshot is the empty workspace aggregate.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `WorkspaceState::default()` in synchronous tests).
	/// The actor starts lazily on the first async write.
	pub fn new() -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(Snapshot::new())),

			Actor: Arc::new(OnceCell::new()),
		}
	}

	/// Runs `Access` with the latest immutable snapshot.
	///
	/// No mutex is taken and the aggregate is not cloned; the closure borrows
	/// the snapshot directly for its duration.
	pub fn Read<R>(&self, Access: impl FnOnce(&Snapshot) -> R) -> R {
		let Snapshot = self.Snapshot.borrow();

		Access({
			let Eliminated: &Snapshot = &**Snapshot;

			Eliminated
		})
	}

	/// Returns a cheap `Arc` clone of the latest snapshot.
	pub fn Snapshot(&self) -> Arc<Snapshot> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Replaces the folder list through the owning actor and returns the
	/// URI-based `(added, removed)` delta computed by the actor.
	pub(crate) async fn ReplaceFolders(
		&self,

		folders: Vec<WorkSpaceFolderStateDTO>,
	) -> (Vec<WorkSpaceFolderStateDTO>, Vec<WorkSpaceFolderStateDTO>) {
		match self
			.Request::<(Vec<WorkSpaceFolderStateDTO>, Vec<WorkSpaceFolderStateDTO>)>(
				|reply| Command::ReplaceFolders { folders, reply },
			)
			.await
		{
			Some(Delta) => Delta,

			None => (Vec::new(), Vec::new()),
		}
	}

	/// Sets the trust flag through the owning actor.
	pub(crate) async fn SetTrusted(&self, trusted: bool) {
		let _ = self
			.Request::<()>(|reply| Command::SetTrusted { trusted, reply })
			.await;
	}

	/// Sets the configuration path through the owning actor.
	pub(crate) async fn SetConfigurationPath(
		&self,

		path: Option<std::path::PathBuf>,
	) {
		let _ = self
			.Request::<()>(|reply| {
				Command::SetConfigurationPath { path, reply }
			})
			.await;
	}

	/// Sets the active document URI through the owning actor.
	pub(crate) async fn SetActiveDocumentURI(&self, uri: Option<String>) {
		let _ = self
			.Request::<()>(|reply| Command::SetActiveDocumentURI { uri, reply })
			.await;
	}

	/// Replaces the window state through the owning actor.
	pub(crate) async fn SetWindowState(&self, state: WindowStateDTO) {
		let _ = self
			.Request::<()>(|reply| Command::SetWindowState { state, reply })
			.await;
	}

	/// Applies one focus event through the owning actor and returns the
	/// transition computed against the previous actor-owned window state.
	pub(crate) async fn SetWindowFocused(
		&self,

		Focused: bool,
	) -> WindowFocusTransition {
		match self
			.Request::<WindowFocusTransition>(|reply| {
				Command::SetWindowFocused { focused: Focused, reply }
			})
			.await
		{
			Some(Transition) => Transition,

			None => {
				WindowFocusTransition {
					State: self.Read(|Snapshot| Snapshot.WindowState.clone()),

					FocusedChanged: false,

					ActiveChanged: false,
				}
			},
		}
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
				"workspaces",
				"warn: [WorkspaceState] Workspace reactor is not accepting \
				 commands; write skipped"
			);

			return None;
		}

		Applied.await.ok()
	}

	/// Returns the workspace actor handle, starting the actor on first use.
	async fn Actor(&self) -> &ReactorHandle<Command> {
		self.Actor
			.get_or_init(|| {
				async {
					// The actor's initial state is this handle's snapshot at
					// start time. The task is detached: it ends when every
					// `ReactorHandle` clone is dropped and the mailbox closes.
					let Initial = self.Snapshot();

					let (Actor, _Task) = spawn(
						WorkspaceStateReactor::new(
							Initial,
							self.Snapshot.clone(),
						),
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

use super::{
	Command::Command,
	Snapshot::ReactorSnapshotRowType as Snapshot,
	WorkspaceStateReactor::WorkspaceStateReactor,
};
use crate::{
	ApplicationState::{
		DTO::{
			Surface::WindowStateDTO::SurfaceWindowStateDTORowType as WindowStateDTO,
			Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
		},
		State::WorkspaceState::WorkspaceState::WindowFocusTransition::WorkspaceStateWindowFocusTransition as WindowFocusTransition,
	},
	dev_log,
};
