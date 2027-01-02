//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::EntryHandle: Handle

use std::sync::Arc;

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use ::Reactor::Latest::Latest;
use serde_json::Value;
use tokio::sync::{Mutex as AsyncMutex, OnceCell, oneshot};

use super::{
	EntryCommand::Command,
	EntryReactor::EntryReactor,
	EntrySnapshot::ReactorEntrySnapshot as SnapshotMap,
};

/// Bounded capacity of the decoration entries actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the decoration entries reactor.
///
/// Clones share the latest-value snapshot, the lazily started actor handle and
/// the async write-ordering gate. Decoration entries are never behind a
/// blocking mutex: the actor owns them once started and readers borrow the
/// latest immutable snapshot.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the decoration entries.
	Snapshot: Latest<Arc<SnapshotMap>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,

	/// Async gate that orders write commands issued through this handle (and
	/// its clones). Never taken by readers.
	WriteGate: Arc<AsyncMutex<()>>,
}

impl Handle {
	/// Creates a handle whose snapshot is an empty decoration map.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `DecorationsState::default()` in synchronous tests).
	/// The actor starts lazily on the first async write.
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

	/// Stores or overwrites the decoration for `uri` through the owning actor
	/// and awaits the reply sent after the new snapshot is published.
	pub async fn SetDecoration(&self, uri: &str, decoration: Value) {
		let _ = self
			.Dispatch(|reply| {
				Command::SetDecoration {
					uri: uri.to_owned(),
					decoration,
					reply,
				}
			})
			.await;
	}

	/// Removes the decoration for `uri` through the owning actor and awaits the
	/// reply sent after the new snapshot is published.
	pub async fn ClearDecoration(&self, uri: &str) {
		let _ = self
			.Dispatch(|reply| {
				Command::ClearDecoration { uri: uri.to_owned(), reply }
			})
			.await;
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
				"decorations",
				"warn: [DecorationsState] Decoration entries reactor is not \
				 accepting commands; write skipped"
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
						EntryReactor::new(Initial, self.Snapshot.clone()),
						CommandCapacity,
						|_Event: ()| {},
					);

					Actor
				}
			})
			.await
	}
}

use crate::dev_log;