//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::Reactor::Handle: Handle

/// Bounded capacity of the tree views actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the tree views reactor.
///
/// Clones share the latest-value snapshot, the lazily started actor handle and
/// the async write-ordering gate. The tree view table is never behind a
/// blocking mutex: the actor owns it once started and readers borrow the latest
/// immutable snapshot.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the active tree views table.
	Snapshot: Latest<Arc<SnapshotMap>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,

	/// Async gate that orders write commands issued through this handle (and
	/// its clones). Never taken by readers.
	WriteGate: Arc<AsyncMutex<()>>,
}

impl Handle {
	/// Creates a handle whose snapshot is an empty tree view table.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `TreeViews::default()` in synchronous tests). The
	/// actor starts lazily on the first async write.
	pub fn new() -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(SnapshotMap::new())),

			Actor: Arc::new(OnceCell::new()),

			WriteGate: Arc::new(AsyncMutex::new(())),
		}
	}

	/// Runs `Access` with the latest immutable snapshot.
	///
	/// No mutex is taken and the map is not cloned; the closure borrows the
	/// snapshot directly for its duration.
	pub fn Read<R>(&self, Access: impl FnOnce(&SnapshotMap) -> R) -> R {
		let Snapshot = self.Snapshot.borrow();

		Access({
			let Eliminated: &SnapshotMap = &**Snapshot;

			Eliminated
		})
	}

	/// Returns a cheap `Arc` clone of the latest snapshot.
	pub fn Snapshot(&self) -> Arc<SnapshotMap> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Inserts or replaces a tree view row through the owning actor.
	pub async fn AddOrUpdate(&self, id: String, tree_view: TreeViewStateDTO) {
		let _ = self
			.Dispatch(|reply| Command::AddOrUpdate { id, tree_view, reply })
			.await;
	}

	/// Removes a tree view row through the owning actor.
	pub async fn Remove(&self, id: &str) {
		let _ = self
			.Dispatch(|reply| Command::Remove { id: id.to_string(), reply })
			.await;
	}

	/// Drops every tree view row through the owning actor.
	pub async fn Clear(&self) {
		let _ = self.Dispatch(|reply| Command::Clear { reply }).await;
	}

	/// Sets an existing tree view's visibility flag through the owning actor.
	pub async fn SetVisible(&self, id: &str, visible: bool) {
		let _ = self
			.Dispatch(|reply| {
				Command::SetVisible { id: id.to_string(), visible, reply }
			})
			.await;
	}

	/// Applies `Update` to an existing tree view row through the owning actor;
	/// reports whether the view existed.
	pub async fn Update(
		&self,

		id: &str,

		update: impl FnOnce(&str, &mut TreeViewStateDTO) + Send + 'static,
	) -> bool {
		self.Dispatch(|reply| {
			Command::Update {
				id: id.to_string(),
				update: Box::new(update),
				reply,
			}
		})
		.await
		.unwrap_or(false)
	}

	/// Serializes one write through the ordering gate, sends the command built
	/// from `Build` to the actor, and waits for its reply.
	///
	/// Returns `None` when the actor is not accepting commands (closed) or the
	/// reply channel was dropped.
	async fn Dispatch<R>(
		&self,

		Build: impl FnOnce(oneshot::Sender<R>) -> Command,
	) -> Option<R>
	where
		R: Send + 'static, {
		let _Gate = self.WriteGate.lock().await;

		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor.send(Build(Reply)).await.is_err() {
			dev_log!(
				"extensions",
				"warn: [TreeViews] Tree views reactor is not accepting \
				 commands; write skipped"
			);

			return None;
		}

		Applied.await.ok()
	}

	/// Returns the aggregate's actor handle, starting the actor on first use.
	async fn Actor(&self) -> &ReactorHandle<Command> {
		self.Actor
			.get_or_init(|| {
				async {
					// The actor's initial state is this handle's snapshot at
					// start time. The task is detached: it ends when every
					// `ReactorHandle` clone is dropped and the mailbox closes.
					let Initial = self.Snapshot();

					let (Actor, _Task) = spawn(
						TreeViewsReactor::new(Initial, self.Snapshot.clone()),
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
use tokio::sync::{Mutex as AsyncMutex, OnceCell, oneshot};

use super::{
	Command::Command,
	Snapshot::ReactorSnapshotTypeType as SnapshotMap,
	TreeViewsReactor::TreeViewsReactor,
};
use crate::{
	ApplicationState::DTO::Surface::TreeViewStateDTO::SurfaceTreeViewStateDTO as TreeViewStateDTO,
	dev_log,
};
