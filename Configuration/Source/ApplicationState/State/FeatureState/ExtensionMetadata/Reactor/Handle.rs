//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata::Reactor::Handle: Handle

/// Bounded capacity of the extension metadata actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the extension metadata reactor.
///
/// Clones share the latest-value snapshot, the lazily started actor handle and
/// the async command-ordering gate. The metadata map is never behind a
/// blocking mutex: the actor owns it once started and readers borrow the
/// latest immutable snapshot.
///
/// Synchronous readers (`Read`, `Snapshot`, `Get`, `GetAll`, `Len`,
/// `Contains`, `IsEmpty`) mirror the default store's read results without an
/// actor round-trip. Writes (`Merge`, `Remove`, `Clear`) and the async read
/// commands (`GetAsync`, `GetAllAsync`, `LenAsync`, `ContainsAsync`) are typed
/// commands sent to the owning actor.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the metadata map.
	Snapshot: Latest<Arc<SnapshotMap>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first commands initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,

	/// Async gate that orders commands issued through this handle (and its
	/// clones). Never taken by snapshot readers.
	WriteGate: Arc<AsyncMutex<()>>,
}

impl Handle {
	/// Creates a handle whose snapshot is an empty metadata map.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from the process-global `Store` on a synchronous read).
	/// The actor starts lazily on the first async command.
	pub fn new() -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(BBTreeMap::new())),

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

	/// Returns the stored metadata object for `ID` from the latest snapshot.
	pub fn Get(&self, ID: &str) -> Option<Value> {
		self.Read(|Map| Map.read(ID, |_, Stored| Stored.clone()))
	}

	/// Whether the latest snapshot holds an entry for `ID`.
	pub fn Contains(&self, ID: &str) -> bool {
		self.Read(|Map| Map.contains_key(ID))
	}

	/// Whether the latest snapshot holds no metadata entry.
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

	/// Returns a detached copy of the whole latest snapshot in ascending
	/// identifier order.
	pub fn GetAll(&self) -> SnapshotMap {
		self.Read(|Map| {
			let All = BBTreeMap::new();

			let _ = Map.scan::<String, ()>(.., |Key, Stored| {
				let _ = All.insert(Key.clone(), Stored.clone());

				ControlFlow::Continue(())
			});

			All
		})
	}

	/// Merges `Metadata` into the entry for `ID` through the owning actor and
	/// returns the merged object, or `None` when the actor is not accepting
	/// commands.
	pub async fn Merge(
		&self,

		ID: &str,

		Metadata: &Map<String, Value>,
	) -> Option<Value> {
		self.Dispatch(|reply| {
			Command::Merge {
				id: ID.to_string(),

				metadata: Metadata.clone(),

				reply,
			}
		})
		.await
	}

	/// Removes the entry for `ID` through the owning actor; `Some(bool)` tells
	/// whether an entry existed, `None` when the actor is not accepting
	/// commands.
	pub async fn Remove(&self, ID: &str) -> Option<bool> {
		self.Dispatch(|reply| Command::Remove { id: ID.to_string(), reply })
			.await
	}

	/// Drops every entry through the owning actor and returns how many were
	/// removed, or `None` when the actor is not accepting commands.
	pub async fn Clear(&self) -> Option<usize> {
		self.Dispatch(|reply| Command::Clear { reply }).await
	}

	/// Reads the entry for `ID` through the owning actor (typed `Get`
	/// command), linearized with writes.
	pub async fn GetAsync(&self, ID: &str) -> Option<Value> {
		self.Dispatch(|reply| Command::Get { id: ID.to_string(), reply })
			.await
			.flatten()
	}

	/// Reads a detached copy of the whole map through the owning actor (typed
	/// `GetAll` command).
	pub async fn GetAllAsync(&self) -> Option<SnapshotMap> {
		self.Dispatch(|reply| Command::GetAll { reply }).await
	}

	/// Reads the entry count through the owning actor (typed `Len` command).
	pub async fn LenAsync(&self) -> Option<usize> {
		self.Dispatch(|reply| Command::Len { reply }).await
	}

	/// Reads whether `ID` exists through the owning actor (typed `Contains`
	/// command).
	pub async fn ContainsAsync(&self, ID: &str) -> Option<bool> {
		self.Dispatch(|reply| Command::Contains { id: ID.to_string(), reply })
			.await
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
				"extensions",
				"warn: [ExtensionMetadata] Extension metadata reactor is not \
				 accepting commands; command skipped"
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
						ExtensionMetadataReactor::new(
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

use std::{ops::ControlFlow, sync::Arc};

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use ::Reactor::Latest::Latest;
use bbtree::BBTreeMap;
use serde_json::{Map, Value};
use tokio::sync::{Mutex as AsyncMutex, OnceCell, oneshot};

use super::{
	Command::Command,
	ExtensionMetadataReactor::ExtensionMetadataReactor,
	Snapshot::ReactorSnapshotTypeType as SnapshotMap,
};
use crate::dev_log;
