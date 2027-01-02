//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::Reactor::Handle: Handle

/// Bounded capacity of the markers actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the markers reactor.
///
/// Clones share the latest-value snapshot, the lazily started actor handle and
/// the async write-ordering gate. Marker state is never behind a blocking
/// mutex: the actor owns it once started and readers borrow the latest
/// immutable `Arc<Snapshot>`.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the marker state.
	Snapshot: Latest<Arc<Snapshot>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,

	/// Async gate that orders write commands issued through this handle (and
	/// its clones). Never taken by readers.
	WriteGate: Arc<AsyncMutex<()>>,
}

impl Handle {
	/// Creates a handle whose snapshot is empty marker state.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `MarkerState::default()` in synchronous tests). The
	/// actor starts lazily on the first async write.
	pub fn new() -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(Snapshot {
				ActiveCustomDocuments: Default::default(),
				ActiveStatusBarItems: Default::default(),
			})),

			Actor: Arc::new(OnceCell::new()),

			WriteGate: Arc::new(AsyncMutex::new(())),
		}
	}

	/// Runs `Access` with the latest immutable snapshot.
	///
	/// No mutex is taken and the state is not cloned; the closure borrows the
	/// snapshot directly for its duration.
	pub fn Read<R>(&self, Access: impl FnOnce(&Snapshot) -> R) -> R {
		let Current = self.Snapshot.borrow();

		Access({
			let Eliminated: &Snapshot = &**Current;

			Eliminated
		})
	}

	/// Returns a cheap `Arc` clone of the latest immutable snapshot.
	pub fn Snapshot(&self) -> Arc<Snapshot> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Inserts or replaces a custom document through the owning actor.
	pub async fn AddOrUpdateCustomDocument(
		&self,

		id: String,

		document: CustomDocumentStateDTO,
	) {
		let _ = self
			.Dispatch(|reply| {
				Command::AddOrUpdateCustomDocument { id, document, reply }
			})
			.await;
	}

	/// Removes a custom document by ID through the owning actor.
	pub async fn RemoveCustomDocument(&self, id: &str) {
		let _ = self
			.Dispatch(|reply| {
				Command::RemoveCustomDocument { id: id.to_string(), reply }
			})
			.await;
	}

	/// Inserts or replaces a status bar item through the owning actor.
	pub async fn AddOrUpdateStatusBarItem(
		&self,

		id: String,

		item: StatusBarDTO,
	) {
		let _ = self
			.Dispatch(|reply| {
				Command::AddOrUpdateStatusBarItem { id, item, reply }
			})
			.await;
	}

	/// Removes a status bar item by ID through the owning actor.
	pub async fn RemoveStatusBarItem(&self, id: &str) {
		let _ = self
			.Dispatch(|reply| {
				Command::RemoveStatusBarItem { id: id.to_string(), reply }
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

		self.SendOrdered(Build).await
	}

	/// Sends one command to the already-started (or starting) actor and waits
	/// for its reply. Callers hold the write-ordering gate.
	async fn SendOrdered<R>(
		&self,

		Build: impl FnOnce(oneshot::Sender<R>) -> Command,
	) -> Option<R>
	where
		R: Send + 'static, {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor.send(Build(Reply)).await.is_err() {
			dev_log!(
				"extensions",
				"warn: [MarkerState] Markers reactor is not accepting commands; \
				 write skipped"
			);

			return None;
		}

		Applied.await.ok()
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
						MarkersReactor::new(Initial, self.Snapshot.clone()),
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
use Common::StatusBar::DTO::StatusBarDTORow as StatusBarDTO;
use tokio::sync::{Mutex as AsyncMutex, OnceCell, oneshot};

use super::{
	Command::Command,
	MarkersReactor::MarkersReactor,
	Snapshot::Snapshot,
};
use crate::ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO;
use crate::dev_log;
