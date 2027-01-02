//! # LibraryMountain::ApplicationState::State::ConfigurationState::Reactor::Handle: Handle

use std::sync::Arc;

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use ::Reactor::Latest::Latest;
use serde_json::Value;
use tokio::sync::{Mutex as AsyncMutex, OnceCell, oneshot};

use super::{Command::Command, ConfigurationReactor::ConfigurationReactor};

/// Bounded capacity of a scope actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to one configuration scope's reactor.
///
/// Clones share the latest-value snapshot, the lazily started actor handle and
/// the async write-ordering gate. Configuration state itself is never behind a
/// blocking mutex: the actor owns the tree once started and readers borrow the
/// latest immutable `Arc<Value>` snapshot.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of this scope's tree.
	Snapshot: Latest<Arc<Value>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,

	/// Async gate that orders write requests issued through this handle (and
	/// its clones) so read-modify-write updates do not overwrite each other.
	/// Never taken by readers.
	WriteGate: Arc<AsyncMutex<()>>,
}

impl Handle {
	/// Creates a handle whose snapshot is an empty JSON object.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `ConfigurationState::default()` in synchronous
	/// tests). The actor starts lazily on the first async write.
	pub fn new() -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(Value::Object(
				serde_json::Map::new(),
			))),

			Actor: Arc::new(OnceCell::new()),

			WriteGate: Arc::new(AsyncMutex::new(())),
		}
	}

	/// Runs `Access` with the latest immutable snapshot tree.
	///
	/// No mutex is taken and the tree is not cloned; the closure borrows the
	/// snapshot directly for its duration.
	pub fn Read<R>(&self, Access: impl FnOnce(&Value) -> R) -> R {
		let Snapshot = self.Snapshot.borrow();

		Access({
			let Eliminated: &Value = &**Snapshot;

			Eliminated
		})
	}

	/// Returns a cheap `Arc` clone of the latest snapshot.
	pub fn Snapshot(&self) -> Arc<Value> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Replaces this scope's tree through its owning actor and awaits the
	/// reply sent after the new snapshot is published.
	pub async fn Replace(&self, value: Value) {
		let _Gate = self.WriteGate.lock().await;

		self.ReplaceOrdered(value).await;
	}

	/// Reads the latest snapshot, derives the next tree with `Transform`, then
	/// replaces the tree through the owning actor and awaits the reply.
	///
	/// The read-modify-write sequence is serialized with other writes issued
	/// through this handle and its clones, so concurrent updates do not lose
	/// each other's keys. Readers remain lock-free and are never blocked.
	pub async fn Update<Transform>(&self, Transform: Transform)
	where
		Transform: FnOnce(&Value) -> Value, {
		let _Gate = self.WriteGate.lock().await;

		let Current = self.Snapshot();

		self.ReplaceOrdered(Transform({
			let Eliminated: &Value = &Current;

			Eliminated
		}))
		.await;
	}

	/// Returns the scope's actor handle, starting the actor on first use.
	async fn Actor(&self) -> &ReactorHandle<Command> {
		self.Actor
			.get_or_init(|| {
				async {
					// The actor's initial state is this handle's snapshot at
					// start time. The task is detached: it ends when every
					// `ReactorHandle` clone is dropped and the mailbox closes.
					let Initial = self.Snapshot();

					let (Actor, _Task) = spawn(
						ConfigurationReactor::new(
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

	/// Sends one `Replace` command to the already-started (or starting) actor
	/// and waits for its reply. Callers hold the write-ordering gate.
	async fn ReplaceOrdered(&self, value: Value) {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor.send(Command::Replace { value, reply: Reply }).await.is_err() {
			dev_log!(
				"config",
				"warn: [ConfigurationState] Configuration reactor is not \
				 accepting commands; replace skipped"
			);

			return;
		}

		let _ = Applied.await;
	}
}

use crate::dev_log;