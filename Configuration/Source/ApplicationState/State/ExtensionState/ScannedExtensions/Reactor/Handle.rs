//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::Reactor::Handle: Handle

use std::{
	borrow::Borrow,
	ops::{ControlFlow, RangeBounds},
	sync::Arc,
};

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use ::Reactor::Latest::Latest;
use tokio::sync::{Mutex as AsyncMutex, OnceCell, oneshot};

use super::{
	Command::Command,
	ScannedExtensionsReactor::ScannedExtensionsReactor,
	Snapshot::ReactorSnapshotTypeType as SnapshotMap,
};

/// Bounded capacity of the scanned extensions actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the scanned extensions reactor.
///
/// Clones share the latest-value snapshot, the lazily started actor handle and
/// the async write-ordering gate. The extension table is never behind a
/// blocking mutex: the actor owns it once started and readers borrow the latest
/// immutable snapshot.
///
/// Reads mirror `BBTreeMap`'s read surface (`read`, `scan`, `range_cloned`,
/// `contains_key`, `is_empty`) with the same closure and ordering semantics, so
/// existing read-only callers keep their synchronous code. `Read` and
/// `Snapshot` expose the whole snapshot map directly.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the scanned-extension table.
	Snapshot: Latest<Arc<SnapshotMap>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,

	/// Async gate that orders write commands issued through this handle (and
	/// its clones). Never taken by readers.
	WriteGate: Arc<AsyncMutex<()>>,
}

impl Handle {
	/// Creates a handle whose snapshot is an empty scanned-extension table.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from
	/// `ScannedExtensions::ExtensionStateScannedExtensionsRow::default()` in
	/// synchronous tests). The actor starts lazily on the first async write.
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

	/// Runs `f` on the extension stored under `key` and returns what `f`
	/// returned; `None` without one. Mirrors `BBTreeMap::read`.
	pub fn read<Q, R>(
		&self,

		key: &Q,

		f: impl FnOnce(&String, &ExtensionDescriptionStateDTO) -> R,
	) -> Option<R>
	where
		String: Borrow<Q>,
		Q: Ord + ?Sized, {
		self.Read(|Map| {
			Map.get_key_value(key)
				.map(|(Stored, Extension)| f(Stored, &**Extension))
		})
	}

	/// Runs `f` on every extension whose identifier lies in `range`, in
	/// ascending identifier order, until `f` breaks; returns what `f` broke
	/// with, or `None` if it never did. Mirrors `BBTreeMap::scan`.
	pub fn scan<Q, R>(
		&self,

		range: impl RangeBounds<Q>,

		mut f: impl FnMut(&String, &ExtensionDescriptionStateDTO) -> ControlFlow<R>,
	) -> Option<R>
	where
		String: Borrow<Q>,
		Q: Ord + ?Sized, {
		self.Read(|Map| {
			for (Identifier, Extension) in Map.range::<Q, _>(range) {
				if let ControlFlow::Break(Value) = f(Identifier, &**Extension) {
					return Some(Value);
				}
			}

			None
		})
	}

	/// Returns clones of the extensions whose identifiers lie in `range`, in
	/// ascending identifier order. Mirrors `BBTreeMap::range_cloned` item type
	/// and ordering, collected from one immutable snapshot.
	pub fn range_cloned<Q, R>(
		&self,

		range: R,
	) -> std::vec::IntoIter<(String, ExtensionDescriptionStateDTO)>
	where
		String: Borrow<Q> + Clone,
		Q: Ord + ?Sized,
		R: RangeBounds<Q>, {
		self.Read(|Map| {
			Map.range::<Q, R>(range)
				.map(|(Identifier, Extension)| {
					(Identifier.clone(), (**Extension).clone())
				})
				.collect::<Vec<_>>()
		})
		.into_iter()
	}

	/// Whether the table holds an extension under `key`. Mirrors
	/// `BBTreeMap::contains_key`.
	pub fn contains_key<Q>(&self, key: &Q) -> bool
	where
		String: Borrow<Q>,
		Q: Ord + ?Sized, {
		self.Read(|Map| Map.contains_key(key))
	}

	/// Whether the table holds no scanned extension.
	pub fn is_empty(&self) -> bool { self.Read(|Map| Map.is_empty()) }

	/// Number of scanned extensions currently stored.
	pub fn len(&self) -> usize { self.Read(|Map| Map.len()) }

	/// Inserts or replaces an extension through the owning actor and awaits the
	/// reply sent after the new snapshot is published.
	pub async fn AddOrUpdate(
		&self,

		identifier: String,

		extension: ExtensionDescriptionStateDTO,
	) {
		let _ = self
			.Dispatch(|reply| {
				Command::AddOrUpdate { identifier, extension, reply }
			})
			.await;
	}

	/// Removes an extension through the owning actor and awaits the reply sent
	/// after the new snapshot is published.
	pub async fn Remove(&self, identifier: &str) {
		let _ = self
			.Dispatch(|reply| {
				Command::Remove { identifier: identifier.to_string(), reply }
			})
			.await;
	}

	/// Drops every scanned extension through the owning actor and awaits the
	/// reply sent after the empty snapshot is published.
	pub async fn Clear(&self) {
		let _ = self.Dispatch(|reply| Command::Clear { reply }).await;
	}

	/// Replaces every scanned extension through the owning actor and awaits the
	/// reply sent after the replacement snapshot is published.
	pub async fn SetAll(
		&self,

		extensions: BBTreeMap<String, ExtensionDescriptionStateDTO>,
	) {
		let _ =
			self.Dispatch(|reply| Command::SetAll { extensions, reply }).await;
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
				"warn: [ScannedExtensions] Scanned extensions reactor is not \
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
						ScannedExtensionsReactor::new(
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

use bbtree::unsync::BBTreeMap;

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	dev_log,
};