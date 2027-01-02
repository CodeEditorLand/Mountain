//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::Reactor::Handle: Handle

/// Bounded capacity of the document actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the open-document reactor.
///
/// Clones share the latest-value snapshot, the lazily started actor handle and
/// the async write-ordering gate. The document map is never behind a blocking
/// mutex: the actor owns the map once started and readers borrow the latest
/// immutable `Arc<BBTreeMap<...>>` snapshot.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the open-document map.
	Snapshot: Latest<Arc<BBTreeMap<String, DocumentStateDTO>>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,

	/// Async gate that orders write requests issued through this handle (and
	/// its clones) so read-modify-write updates do not overwrite each other.
	/// Never taken by readers.
	WriteGate: Arc<AsyncMutex<()>>,
}

impl Handle {
	/// Creates a handle whose snapshot is an empty document map.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `Documents::default()` in synchronous tests). The
	/// actor starts lazily on the first async write.
	pub fn new() -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(BBTreeMap::new())),

			Actor: Arc::new(OnceCell::new()),

			WriteGate: Arc::new(AsyncMutex::new(())),
		}
	}

	/// Returns a cheap `Arc` clone of the latest immutable snapshot.
	pub fn Snapshot(&self) -> Arc<BBTreeMap<String, DocumentStateDTO>> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Runs `Access` with the latest immutable snapshot's value for `key`.
	///
	/// No mutex is taken and the map is not cloned; the closure borrows the
	/// snapshot directly for its duration.
	pub fn read<Q, R>(
		&self,

		key: &Q,

		Access: impl FnOnce(&String, &DocumentStateDTO) -> R,
	) -> Option<R>
	where
		String: Borrow<Q>,
		Q: Ord + ?Sized, {
		let Snapshot = self.Snapshot.borrow();

		let Map: &BBTreeMap<String, DocumentStateDTO> = &**Snapshot;

		Map.read(key, Access)
	}

	/// Whether the latest snapshot holds an entry for `key`.
	pub fn contains_key<Q>(&self, key: &Q) -> bool
	where
		String: Borrow<Q>,
		Q: Ord + ?Sized, {
		let Snapshot = self.Snapshot.borrow();

		let Map: &BBTreeMap<String, DocumentStateDTO> = &**Snapshot;

		Map.contains_key(key)
	}

	/// Scans the latest immutable snapshot in key order.
	pub fn scan<Q, R>(
		&self,

		range: impl RangeBounds<Q>,

		Access: impl FnMut(&String, &DocumentStateDTO) -> ControlFlow<R>,
	) -> Option<R>
	where
		String: Borrow<Q>,
		Q: Ord + ?Sized, {
		let Snapshot = self.Snapshot.borrow();

		let Map: &BBTreeMap<String, DocumentStateDTO> = &**Snapshot;

		Map.scan::<Q, R>(range, Access)
	}

	/// Inserts a new document or replaces the document stored at `uri`, then
	/// awaits the reply sent after the new snapshot is published.
	pub async fn insert(&self, uri: String, document: DocumentStateDTO) {
		let _Gate = self.WriteGate.lock().await;

		self.InsertOrdered(uri, document).await;
	}

	/// Removes the document stored at `uri` and returns it, if present.
	///
	/// Awaits the reply sent after the new snapshot is published, so a caller
	/// that receives `Some(document)` can rely on the removal being visible
	/// to readers.
	pub async fn remove(&self, uri: &str) -> Option<DocumentStateDTO> {
		let _Gate = self.WriteGate.lock().await;

		let Actor = self.Actor().await;

		let (Reply, Removed) = oneshot::channel();

		if Actor
			.send(Command::Remove { uri: uri.to_owned(), reply: Reply })
			.await
			.is_err()
		{
			dev_log!(
				"model",
				"warn: [DocumentState] Document reactor is not accepting \
				 commands; remove skipped"
			);

			return None;
		}

		Removed.await.unwrap_or(None)
	}

	/// Removes every open document and awaits the reply sent after the empty
	/// snapshot is published.
	pub async fn clear(&self) {
		let _Gate = self.WriteGate.lock().await;

		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor.send(Command::Clear { reply: Reply }).await.is_err() {
			dev_log!(
				"model",
				"warn: [DocumentState] Document reactor is not accepting \
				 commands; clear skipped"
			);

			return;
		}

		let _ = Applied.await;
	}

	/// Reads the latest snapshot, derives the next document with `Transform`,
	/// then stores it through the owning actor and awaits the reply.
	///
	/// Returns `None` without calling `Transform` when `uri` is absent, and
	/// otherwise returns what `Transform` returned. The read-modify-write
	/// sequence is serialized with other writes issued through this handle and
	/// its clones, so concurrent updates do not lose each other's changes.
	/// Readers remain lock-free and are never blocked.
	pub async fn update<R>(
		&self,

		uri: &str,

		Transform: impl FnOnce(&str, &mut DocumentStateDTO) -> R,
	) -> Option<R> {
		let _Gate = self.WriteGate.lock().await;

		let Current = self.Snapshot();

		let mut Document = Current.read(uri, |_, Document| Document.clone())?;

		let Result = Transform(uri, &mut Document);

		self.InsertOrdered(uri.to_owned(), Document).await;

		Some(Result)
	}

	/// Returns the actor handle, starting the actor on first use.
	async fn Actor(&self) -> &ReactorHandle<Command> {
		self.Actor
			.get_or_init(|| {
				async {
					// The actor's initial state is this handle's snapshot at
					// start time. The task is detached: it ends when every
					// `ReactorHandle` clone is dropped and the mailbox closes.
					let Initial = self.Snapshot();

					let (Actor, _Task) = spawn(
						DocumentReactor::new(Initial, self.Snapshot.clone()),
						CommandCapacity,
						|_Event: ()| {},
					);

					Actor
				}
			})
			.await
	}

	/// Sends one `AddOrUpdate` command to the already-started (or starting)
	/// actor and waits for its reply. Callers hold the write-ordering gate.
	async fn InsertOrdered(&self, uri: String, document: DocumentStateDTO) {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor
			.send(Command::AddOrUpdate { uri, document, reply: Reply })
			.await
			.is_err()
		{
			dev_log!(
				"model",
				"warn: [DocumentState] Document reactor is not accepting \
				 commands; add/update skipped"
			);

			return;
		}

		let _ = Applied.await;
	}
}

use std::{
	borrow::Borrow,
	ops::{ControlFlow, RangeBounds},
	sync::Arc,
};

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use ::Reactor::Latest::Latest;
use bbtree::BBTreeMap;
use tokio::sync::{Mutex as AsyncMutex, OnceCell, oneshot};

use super::{Command::Command, DocumentReactor::DocumentReactor};
use crate::ApplicationState::DTO::Document::DocumentStateDTO::DocumentDocumentStateDTO as DocumentStateDTO;
use crate::dev_log;
