//! # LibraryMountain::ApplicationState::State::FeatureState::State::LanguageProviderCancellations::Handle: Handle

use std::sync::Arc;

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use ::Reactor::Latest::Latest;
use tokio::sync::{Mutex as AsyncMutex, OnceCell, oneshot, watch};

use super::{
	Command::Command,
	Reactor::LanguageProviderCancellationsReactor,
	Snapshot::Snapshot,
};

/// Bounded capacity of the cancellations actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the language-provider cancellations reactor.
///
/// Clones share the latest-value snapshot, the lazily started actor handle and
/// the async write-ordering gate. The map is never behind a blocking mutex: the
/// actor owns it once started and readers borrow the latest immutable
/// snapshot.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the pending cancellations.
	Snapshot: Latest<Arc<Snapshot>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,

	/// Async gate that orders write commands issued through this handle (and
	/// its clones). Never taken by readers.
	WriteGate: Arc<AsyncMutex<()>>,
}

impl Handle {
	/// Creates a handle whose snapshot has no pending cancellations.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `FeatureState::State::FeatureStateStateRow::default()`
	/// in synchronous tests). The actor starts lazily on the first async write.
	pub fn new() -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(Snapshot {
				Cancellations: Default::default(),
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

	/// Returns a clone of the pending cancellation sender for `id`, when one is
	/// registered.
	pub fn Sender(&self, id: &str) -> Option<watch::Sender<bool>> {
		self.Read(|Snapshot| Snapshot.Cancellations.get(id).cloned())
	}

	/// Whether a cancellation sender is registered for `id`.
	pub fn Contains(&self, id: &str) -> bool {
		self.Read(|Snapshot| Snapshot.Cancellations.contains_key(id))
	}

	/// Number of pending cancellation senders.
	pub fn Len(&self) -> usize {
		self.Read(|Snapshot| Snapshot.Cancellations.len())
	}

	/// Whether no cancellation sender is pending.
	pub fn IsEmpty(&self) -> bool { self.Len() == 0 }

	/// Inserts or replaces the cancellation sender for `id` through the owning
	/// actor and awaits the reply sent after the new snapshot is published.
	pub async fn Register(&self, id: String, sender: watch::Sender<bool>) {
		let _ = self
			.Dispatch(|reply| Command::Register { id, sender, reply })
			.await;
	}

	/// Removes the cancellation sender for `id` through the owning actor and
	/// returns it when present.
	pub async fn Take(&self, id: String) -> Option<watch::Sender<bool>> {
		self.Dispatch(|reply| Command::Take { id, reply }).await.flatten()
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
				"language",
				"warn: [LanguageProviderCancellations] reactor is not accepting \
				 commands; write skipped"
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
						LanguageProviderCancellationsReactor::new(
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

use crate::dev_log;