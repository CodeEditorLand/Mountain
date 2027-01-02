//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::Handle: Handle

use std::sync::Arc;

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use ::Reactor::Latest::Latest;
use serde_json::Value;
use tokio::sync::{Mutex as AsyncMutex, OnceCell, oneshot};

use super::{
	Command::{Change, Command, EntryChange},
	RegistryReactor::RegistryReactor,
	Snapshot::ReactorSnapshotTypeType as SnapshotMap,
};

/// Bounded capacity of one registry actor's command mailbox.
pub(super) const CommandCapacity: usize = 256;

/// Cheaply cloneable handle to one MainThread registry reactor.
///
/// Clones share the latest-value snapshot, the lazily started actor handle and
/// the async write-ordering gate. The registry map is never behind a blocking
/// mutex: the actor owns it once started and readers borrow the latest
/// immutable snapshot.
///
/// Synchronous readers (`Get`, `Contains`, `Keys`, `Values`, `Len`, `IsEmpty`)
/// keep the default `Core::Registry::CoreRegistryRowType` signatures. The
/// original-named writers (`Insert`, `Remove`, `Update`, `UpdateEntry`,
/// `Merge`, `Append`, `Take`, `AppendField`, `SetField`, `Increment`, `Clear`)
/// are `async fn`: each awaits the actor's reply after the new snapshot has
/// been published. Synchronous boundaries use the `*Detached` bridge variants,
/// which enqueue the same typed command without waiting and return a neutral
/// value.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the registry entries.
	Snapshot: Latest<Arc<SnapshotMap>>,

	/// Handle to the started actor. Shared across clones through `Arc` so
	/// concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,

	/// Async gate that orders write commands issued through this handle (and
	/// its clones). Never taken by readers.
	WriteGate: Arc<AsyncMutex<()>>,
}

impl Default for Handle {
	fn default() -> Self { Self::new() }
}

impl Handle {
	/// Creates a handle whose snapshot is an empty registry.
	///
	/// Outside a Tokio runtime this spawns nothing, so it is safe to call from
	/// synchronous tests and `Default`; the actor starts lazily on the first
	/// async write. Inside a Tokio runtime the actor starts immediately so
	/// synchronous `*Detached` writes enqueue in call order.
	pub fn new() -> Self {
		let Handle = Self {
			Snapshot: Latest::new(Arc::new(SnapshotMap::new())),

			Actor: Arc::new(OnceCell::new()),

			WriteGate: Arc::new(AsyncMutex::new(())),
		};

		Handle.EnsureActorSync();

		Handle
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

	/// Returns a clone of the value stored under `Key`.
	pub fn Get(&self, Key: &str) -> Option<Value> {
		self.Read(|Map| Map.get(Key).map(|Entry| (**Entry).clone()))
	}

	/// Returns `true` when `Key` is present.
	pub fn Contains(&self, Key: &str) -> bool {
		self.Read(|Map| Map.contains_key(Key))
	}

	/// Returns every stored key in sorted order.
	pub fn Keys(&self) -> Vec<String> {
		self.Read(|Map| Map.keys().cloned().collect())
	}

	/// Returns clones of every stored value in key order.
	pub fn Values(&self) -> Vec<Value> {
		self.Read(|Map| Map.values().map(|Entry| (**Entry).clone()).collect())
	}

	/// Returns the number of stored entries.
	pub fn Len(&self) -> usize { self.Read(|Map| Map.len()) }

	/// Returns `true` when the registry has no entries.
	pub fn IsEmpty(&self) -> bool { self.Read(|Map| Map.is_empty()) }

	/// Stores `Entry` under `Key`, returning the replaced value.
	pub async fn Insert(
		&self,

		Key: impl Into<String>,

		Entry: Value,
	) -> Option<Value> {
		let Key = Key.into();

		self.Dispatch(move |reply| {
			Command::Insert { key: Key, value: Entry, reply }
		})
		.await
		.flatten()
	}

	/// Removes and returns the value stored under `Key`.
	pub async fn Remove(&self, Key: &str) -> Option<Value> {
		let Key = Key.to_string();

		self.Dispatch(move |reply| Command::Remove { key: Key, reply })
			.await
			.flatten()
	}

	/// Removes and returns the value stored under `Key`.
	///
	/// `Take` is an alias of `Remove` on the reactor handle, kept so callers
	/// using the documented registry `Take` operation work in both storage
	/// modes.
	pub async fn Take(&self, Key: &str) -> Option<Value> {
		let Key = Key.to_string();

		self.Dispatch(move |reply| Command::Take { key: Key, reply })
			.await
			.flatten()
	}

	/// Applies `Change` to the value stored under `Key`; `false` when absent.
	pub async fn Update<F>(&self, Key: &str, Change: F) -> bool
	where
		F: FnOnce(&mut Value) + Send + 'static, {
		let Key = Key.to_string();

		self.Dispatch(move |reply| {
			Command::Update {
				key: Key,
				change: Box::new(Change) as Change,
				reply,
			}
		})
		.await
		.unwrap_or(false)
	}

	/// Applies `Change` to the object stored under `Key`, coercing a missing
	/// or non-object entry to an empty object first; `false` when absent.
	pub async fn UpdateEntry<F>(&self, Key: &str, Change: F) -> bool
	where
		F: FnOnce(&mut serde_json::Map<String, Value>) + Send + 'static, {
		let Key = Key.to_string();

		self.Dispatch(move |reply| {
			Command::UpdateEntry {
				key: Key,
				change: Box::new(Change) as EntryChange,
				reply,
			}
		})
		.await
		.unwrap_or(false)
	}

	/// Inserts `Patch` when `Key` is absent; otherwise shallow-merges object
	/// fields into an object entry (or replaces a non-object entry).
	pub async fn Merge(
		&self,

		Key: impl Into<String>,

		Patch: Value,
	) -> Option<Value> {
		let Key = Key.into();

		self.Dispatch(move |reply| {
			Command::Merge { key: Key, patch: Patch, reply }
		})
		.await
		.flatten()
	}

	/// Appends `Item` to the array stored under `Key`, creating the array when
	/// missing or non-array.
	pub async fn Append(&self, Key: impl Into<String>, Item: Value) {
		let Key = Key.into();

		let _ = self
			.Dispatch(move |reply| {
				Command::Append { key: Key, item: Item, reply }
			})
			.await;
	}

	/// Appends `Item` to the array field `Field` of the object stored under
	/// `Key`, creating the entry, object and array as needed.
	pub async fn AppendField(&self, Key: &str, Field: &str, Item: Value) {
		let Key = Key.to_string();

		let Field = Field.to_string();

		let _ = self
			.Dispatch(move |reply| {
				Command::AppendField {
					key: Key,
					field: Field,
					item: Item,
					reply,
				}
			})
			.await;
	}

	/// Sets the field `Field` of the object stored under `Key`; `false` when
	/// `Key` is absent.
	pub async fn SetField(
		&self,

		Key: &str,

		Field: &str,

		FieldValue: Value,
	) -> bool {
		let Key = Key.to_string();

		let Field = Field.to_string();

		self.Dispatch(move |reply| {
			Command::SetField {
				key: Key,
				field: Field,
				value: FieldValue,
				reply,
			}
		})
		.await
		.unwrap_or(false)
	}

	/// Increments the numeric value stored under `Key` by one (starting at
	/// zero when missing or non-numeric) and returns the new value.
	pub async fn Increment(&self, Key: impl Into<String>) -> u64 {
		let Key = Key.into();

		self.Dispatch(move |reply| Command::Increment { key: Key, reply })
			.await
			.unwrap_or(0)
	}

	/// Removes every entry.
	pub async fn Clear(&self) {
		let _ = self.Dispatch(|reply| Command::Clear { reply }).await;
	}

	/// Synchronous detached bridge for `Insert`: enqueues the typed command
	/// without waiting. Always returns immediately; the replaced value is not
	/// reported. Prefer `Insert(...).await` from async callers.
	pub fn InsertDetached(&self, Key: impl Into<String>, Entry: Value) {
		let (Reply, _Applied) = oneshot::channel();

		self.EnqueueDetached(Command::Insert {
			key: Key.into(),
			value: Entry,
			reply: Reply,
		});
	}

	/// Synchronous detached bridge for `Remove`: enqueues the typed command
	/// without waiting and returns `()`. Prefer `Remove(...).await` from async
	/// callers that need the removed value or read-your-writes.
	pub fn RemoveDetached(&self, Key: &str) {
		let (Reply, _Applied) = oneshot::channel();

		self.EnqueueDetached(Command::Remove {
			key: Key.to_string(),
			reply: Reply,
		});
	}

	/// Synchronous detached bridge for `Take`: enqueues the typed command
	/// without waiting and returns `()`. Prefer `Take(...).await` from async
	/// callers that need the taken value or read-your-writes.
	pub fn TakeDetached(&self, Key: &str) {
		let (Reply, _Applied) = oneshot::channel();

		self.EnqueueDetached(Command::Take {
			key: Key.to_string(),
			reply: Reply,
		});
	}

	/// Synchronous detached bridge for `Update`: enqueues the typed command
	/// without waiting and returns `false`. Prefer `Update(...).await` when
	/// the `bool` result or read-your-writes matters.
	pub fn UpdateDetached<F>(&self, Key: &str, Change: F)
	where
		F: FnOnce(&mut Value) + Send + 'static, {
		let (Reply, _Applied) = oneshot::channel();

		self.EnqueueDetached(Command::Update {
			key: Key.to_string(),
			change: Box::new(Change) as Change,
			reply: Reply,
		});
	}

	/// Synchronous detached bridge for `UpdateEntry`: enqueues the typed
	/// command without waiting and returns `false`. Prefer
	/// `UpdateEntry(...).await` when the `bool` result or read-your-writes
	/// matters.
	pub fn UpdateEntryDetached<F>(&self, Key: &str, Change: F)
	where
		F: FnOnce(&mut serde_json::Map<String, Value>) + Send + 'static, {
		let (Reply, _Applied) = oneshot::channel();

		self.EnqueueDetached(Command::UpdateEntry {
			key: Key.to_string(),
			change: Box::new(Change) as EntryChange,
			reply: Reply,
		});
	}

	/// Synchronous detached bridge for `Merge`: enqueues the typed command
	/// without waiting. Always returns immediately; the merged value is not
	/// reported. Prefer `Merge(...).await` from async callers.
	pub fn MergeDetached(&self, Key: impl Into<String>, Patch: Value) {
		let (Reply, _Applied) = oneshot::channel();

		self.EnqueueDetached(Command::Merge {
			key: Key.into(),
			patch: Patch,
			reply: Reply,
		});
	}

	/// Synchronous detached bridge for `Append`: enqueues the typed command
	/// without waiting.
	pub fn AppendDetached(&self, Key: impl Into<String>, Item: Value) {
		let (Reply, _Applied) = oneshot::channel();

		self.EnqueueDetached(Command::Append {
			key: Key.into(),
			item: Item,
			reply: Reply,
		});
	}

	/// Synchronous detached bridge for `AppendField`: enqueues the typed
	/// command without waiting.
	pub fn AppendFieldDetached(&self, Key: &str, Field: &str, Item: Value) {
		let (Reply, _Applied) = oneshot::channel();

		self.EnqueueDetached(Command::AppendField {
			key: Key.to_string(),
			field: Field.to_string(),
			item: Item,
			reply: Reply,
		});
	}

	/// Synchronous detached bridge for `SetField`: enqueues the typed command
	/// without waiting and returns `false`. Prefer `SetField(...).await` when
	/// the `bool` result or read-your-writes matters.
	pub fn SetFieldDetached(&self, Key: &str, Field: &str, FieldValue: Value) {
		let (Reply, _Applied) = oneshot::channel();

		self.EnqueueDetached(Command::SetField {
			key: Key.to_string(),
			field: Field.to_string(),
			value: FieldValue,
			reply: Reply,
		});
	}

	/// Synchronous detached bridge for `Increment`: enqueues the typed command
	/// without waiting and returns `()`. Prefer `Increment(...).await` when
	/// the new numeric value matters.
	pub fn IncrementDetached(&self, Key: impl Into<String>) {
		let (Reply, _Applied) = oneshot::channel();

		self.EnqueueDetached(Command::Increment {
			key: Key.into(),
			reply: Reply,
		});
	}

	/// Synchronous detached bridge for `Clear`: enqueues the typed command
	/// without waiting.
	pub fn ClearDetached(&self) {
		let (Reply, _Applied) = oneshot::channel();

		self.EnqueueDetached(Command::Clear { reply: Reply });
	}

	/// Enqueues one detached command without waiting.
	///
	/// When the actor is already running the command is pushed straight into
	/// its bounded mailbox with `try_send`, preserving call order with other
	/// detached writes. A full mailbox falls back to an async `send`. When no
	/// actor exists (the handle was built outside a Tokio runtime) the write is
	/// spawned on Tauri's async runtime, where the actor starts lazily.
	fn EnqueueDetached(&self, Command: Command) {
		self.EnsureActorSync();

		if let Some(Actor) = self.Actor.get() {
			match Actor.try_send(Command) {
				Ok(()) => {},

				Err(tokio::sync::mpsc::error::TrySendError::Full(Command)) => {
					let Actor = Actor.clone();

					Hosted::Execution::Spawn::Tauri(
						Hosted::Execution::Lane::ExecutionLane::Background,
						async move {
							let _ = Actor.send(Command).await;
						},
					);
				},

				Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) => {
					dev_log!(
						"mainthread",
						"warn: [MainThreadFeatures] registry reactor is not \
						 accepting commands; detached write skipped"
					);
				},
			}

			return;
		}

		let Handle = self.clone();

		Hosted::Execution::Spawn::Tauri(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				Handle.SendDetached(Command).await;
			},
		);
	}

	/// Sends one detached command through the write gate without a reply.
	async fn SendDetached(&self, Command: Command) {
		let _Gate = self.WriteGate.lock().await;

		let Actor = self.Actor().await;

		let _ = Actor.send(Command).await;
	}

	/// Starts the actor synchronously when called inside a Tokio runtime.
	///
	/// Outside a runtime this does nothing, keeping construction lazy and safe
	/// for synchronous tests.
	fn EnsureActorSync(&self) {
		if self.Actor.get().is_some() {
			return;
		}

		if !Hosted::Execution::Runtime::Available() {
			return;
		}

		let ActorSnapshot = self.Snapshot.clone();

		let (Actor, _Task) = spawn(
			RegistryReactor::new(self.Snapshot(), ActorSnapshot),
			CommandCapacity,
			|_Event: ()| {},
		);

		let _ = self.Actor.set(Actor);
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
				"mainthread",
				"warn: [MainThreadFeatures] registry reactor is not accepting \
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
						RegistryReactor::new(Initial, self.Snapshot.clone()),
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