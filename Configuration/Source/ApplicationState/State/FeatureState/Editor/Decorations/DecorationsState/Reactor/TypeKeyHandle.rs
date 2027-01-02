//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::TypeKeyHandle: Handle

/// Bounded capacity of the decoration type-key actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the decoration type-key reactor.
///
/// Clones share the latest-value snapshot, the lazily started actor handle and
/// the async write-ordering gate. Known type keys are never behind a blocking
/// mutex: the actor owns them once started and readers borrow the latest
/// immutable snapshot.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the known type keys.
	Snapshot: Latest<Arc<SnapshotSet>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,

	/// Async gate that orders write commands issued through this handle (and
	/// its clones). Never taken by readers.
	WriteGate: Arc<AsyncMutex<()>>,
}

impl Handle {
	/// Creates a handle whose snapshot is an empty type-key set.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `DecorationsState::default()` in synchronous tests).
	/// The actor starts lazily on the first async write.
	pub fn new() -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(SnapshotSet::new())),

			Actor: Arc::new(OnceCell::new()),

			WriteGate: Arc::new(AsyncMutex::new(())),
		}
	}

	/// Returns a cheap `Arc` clone of the latest snapshot.
	pub fn Snapshot(&self) -> Arc<SnapshotSet> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Whether the latest snapshot contains `key`.
	pub fn contains(&self, key: &str) -> bool {
		self.Snapshot.borrow().contains(key)
	}

	/// Marks `key` as registered through the owning actor and awaits the reply
	/// sent after the new snapshot is published.
	///
	/// Returns `true` only when the key was not already known.
	pub async fn RegisterTypeKey(&self, key: &str) -> bool {
		let _Gate = self.WriteGate.lock().await;

		let Actor = self.Actor().await;

		let (Reply, Registered) = oneshot::channel();

		if Actor
			.send(Command::RegisterTypeKey {
				key: key.to_owned(),
				reply: Reply,
			})
			.await
			.is_err()
		{
			dev_log!(
				"decorations",
				"warn: [DecorationsState] Decoration type-key reactor is not \
				 accepting commands; registration skipped"
			);

			return false;
		}

		Registered.await.unwrap_or(false)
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
						TypeKeyReactor::new(Initial, self.Snapshot.clone()),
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
	TypeKeyCommand::Command,
	TypeKeyReactor::TypeKeyReactor,
	TypeKeySnapshot::ReactorTypeKeySnapshot as SnapshotSet,
};
use crate::dev_log;
