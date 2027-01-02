//! # LibraryMountain::ApplicationState::State::ConfigurationState::ReactorMemento::Handle: Handle

/// Bounded capacity of a memento scope actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to one memento scope's reactor.
///
/// Clones share the latest-value snapshot, the lazily started actor handle and
/// the async write-ordering gate. The map itself is never behind a blocking
/// mutex: the actor owns it once started and readers borrow the latest
/// immutable `Arc<SnapshotMap>` snapshot.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of this scope's map.
	Snapshot: Latest<Arc<SnapshotMap>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,

	/// Async gate that orders write commands issued through this handle (and
	/// its clones). Never taken by readers.
	WriteGate: Arc<AsyncMutex<()>>,
}

impl Handle {
	/// Creates a handle whose snapshot is an empty memento map.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `ConfigurationState::default()` in synchronous
	/// tests). The actor starts lazily on the first async write.
	pub fn new() -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(SnapshotMap::new())),

			Actor: Arc::new(OnceCell::new()),

			WriteGate: Arc::new(AsyncMutex::new(())),
		}
	}

	/// Runs `Access` with the latest immutable snapshot map.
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

	/// Returns a cheap `Arc` clone of the latest snapshot map.
	pub fn Snapshot(&self) -> Arc<SnapshotMap> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Seeds the initial snapshot before the actor starts.
	///
	/// Boot-time hydration uses this to install the persisted map while the
	/// process is still synchronous and outside a Tokio runtime: the snapshot
	/// becomes the actor's initial state when the first async write starts
	/// it. Returns `true` when the snapshot was published. Returns `false`
	/// and leaves the handle unchanged when the actor has already started, in
	/// which case callers must use `ReplaceAll`.
	pub fn SeedInitial(&self, Storage: BBTreeMap<String, Value>) -> bool {
		if self.Actor.get().is_some() {
			return false;
		}

		let mut Next: SnapshotMap = SnapshotMap::new();

		for (Key, Value) in Storage {
			let _ = Next.insert(Key, Value);
		}

		self.Snapshot.publish(Arc::new(Next));

		true
	}

	/// Returns a fresh mutable working copy of the latest snapshot.
	///
	/// Storage consumers use this to run in-place migration and quota
	/// transforms before committing the result through `ReplaceSnapshot`.
	/// The published snapshot itself is never mutated.
	pub fn WorkingCopy(&self) -> Arc<SnapshotMap> {
		let Current = self.Snapshot();

		let Working: SnapshotMap = SnapshotMap::new();

		let _ = Current.scan::<String, ()>(.., |Key, Stored| {
			let _ = Working.insert(Key.clone(), Stored.clone());

			ControlFlow::Continue(())
		});

		Arc::new(Working)
	}

	/// Reads one value from the latest snapshot.
	pub fn GetValue(&self, Key: &str) -> Option<Value> {
		self.Read(|Map| Map.read(Key, |_, Value| Value.clone()))
	}

	/// Returns a detached copy of the whole latest snapshot in ascending key
	/// order.
	pub fn GetAll(&self) -> BBTreeMap<String, Value> {
		self.Read(|Map| Map.range_cloned::<String, _>(..).collect())
	}

	/// Whether the latest snapshot holds no entry.
	pub fn IsEmpty(&self) -> bool { self.Read(|Map| Map.is_empty()) }

	/// Number of entries in the latest snapshot.
	pub fn Len(&self) -> usize {
		self.Read(|Map| {
			let mut Count = 0usize;

			let _ = Map.scan::<String, ()>(.., |_, _| {
				Count += 1;

				ControlFlow::Continue(())
			});

			Count
		})
	}

	/// Inserts or overwrites `Value` under `Key` through the owning actor and
	/// awaits the reply sent after the new snapshot is published.
	pub async fn SetValue(&self, Key: String, Value: Value) {
		let _ = self.SwapValue(Key, Value).await;
	}

	/// Inserts or overwrites `Value` under `Key` and returns the replaced
	/// value, captured atomically by the owning actor.
	///
	/// The outer `Option` is `None` when the actor is not accepting commands
	/// (closed); the inner `Option` is the previous value, `None` when the key
	/// was absent. Change-event publishers use this so their `OldValue` matches
	/// the serialized write order.
	pub async fn SwapValue(
		&self,

		Key: String,

		Value: Value,
	) -> Option<Option<Value>> {
		self.Dispatch(|reply| {
			Command::SetValue { key: Key, value: Value, reply }
		})
		.await
	}

	/// Removes `Key` through the owning actor and awaits the reply sent after
	/// the new snapshot is published.
	pub async fn ClearValue(&self, Key: &str) {
		let _ = self.TakeValue(Key).await;
	}

	/// Removes `Key` and returns the removed value, captured atomically by the
	/// owning actor.
	///
	/// The outer `Option` is `None` when the actor is not accepting commands
	/// (closed); the inner `Option` is the removed value, `None` when the key
	/// was absent. Change-event publishers use this so a clear of a missing key
	/// emits no event and a concurrent clear reports the value it actually
	/// removed.
	pub async fn TakeValue(&self, Key: &str) -> Option<Option<Value>> {
		self.Dispatch(|reply| {
			Command::ClearValue { key: Key.to_string(), reply }
		})
		.await
	}

	/// Replaces every entry with `Storage` through the owning actor and awaits
	/// the reply sent after the new snapshot is published.
	pub async fn ReplaceAll(&self, Storage: BBTreeMap<String, Value>) {
		let _ = self.ReplaceAllReturningOld(Storage).await;
	}

	/// Replaces every entry with `Storage` and returns a detached copy of the
	/// map that was replaced, captured atomically by the owning actor.
	///
	/// Returns `None` only when the actor is not accepting commands (closed).
	/// Change-event publishers use the returned old map to compute the per-key
	/// `Set`/`Clear` diff without racing concurrent writers.
	pub async fn ReplaceAllReturningOld(
		&self,

		Storage: BBTreeMap<String, Value>,
	) -> Option<BBTreeMap<String, Value>> {
		self.Dispatch(|reply| Command::ReplaceAll { storage: Storage, reply })
			.await
	}

	/// Replaces every entry with the entries of `Storage` through the owning
	/// actor and awaits the reply sent after the new snapshot is published.
	pub async fn ReplaceSnapshot(&self, Storage: &SnapshotMap) {
		let All: BBTreeMap<String, Value> =
			Storage.range_cloned::<String, _>(..).collect();

		self.ReplaceAll(All).await;
	}

	/// Removes every entry through the owning actor and awaits the reply sent
	/// after the empty snapshot is published.
	pub async fn ClearAll(&self) { let _ = self.ClearAllReturningOld().await; }

	/// Removes every entry and returns a detached copy of the map that was
	/// removed, captured atomically by the owning actor.
	///
	/// Returns `None` only when the actor is not accepting commands (closed).
	/// Change-event publishers use the returned map to decide whether the
	/// scope had entries and therefore whether a clear-all event is due.
	pub async fn ClearAllReturningOld(
		&self,
	) -> Option<BBTreeMap<String, Value>> {
		self.Dispatch(|reply| Command::ClearAll { reply }).await
	}

	/// Reads one value through the owning actor (typed `GetValue` command),
	/// linearized with writes. Returns `None` when the value is absent or the
	/// actor is not accepting commands.
	pub async fn GetValueAsync(&self, Key: &str) -> Option<Value> {
		self.Dispatch(|reply| Command::GetValue { key: Key.to_string(), reply })
			.await
			.flatten()
	}

	/// Reads a detached copy of the whole map through the owning actor (typed
	/// `GetAll` command), linearized with writes.
	pub async fn GetAllAsync(&self) -> Option<BBTreeMap<String, Value>> {
		self.Dispatch(|reply| Command::GetAll { reply }).await
	}

	/// Serializes one command through the ordering gate, sends the command
	/// built from `Build` to the actor, and waits for its reply.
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
				"config",
				"warn: [ConfigurationState] Memento reactor is not accepting \
				 commands; command skipped"
			);

			return None;
		}

		Applied.await.ok()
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
						MementoReactor::new(Initial, self.Snapshot.clone()),
						CommandCapacity,
						|_Event: ()| {},
					);

					Actor
				}
			})
			.await
	}
}

use std::{ops::ControlFlow, sync::Arc};

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use ::Reactor::Latest::Latest;
use bbtree::unsync::BBTreeMap;
use serde_json::Value;
use tokio::sync::{Mutex as AsyncMutex, OnceCell, oneshot};

use super::{
	Command::Command,
	MementoReactor::MementoReactor,
	Snapshot::ReactorMementoSnapshotType as SnapshotMap,
};
use crate::dev_log;
