//! # LibraryMountain::ApplicationState::State::FeatureState::State::SearchReactor::Handle: Handle

use std::sync::Arc;

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use ::Reactor::Latest::Latest;
use Hosted::Time::Scope::Scope as Cancellation;
use tokio::{
	sync::{Mutex as AsyncMutex, OnceCell, oneshot},
	task::AbortHandle,
};

use super::{
	CancelOutcome::CancelOutcome,
	Command::Command,
	Reactor::SearchReactor,
	Snapshot::Snapshot,
};

/// Bounded capacity of the search actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the in-flight search reactor.
///
/// Clones share the latest-value snapshot, the lazily started actor handle and
/// the async write-ordering gate. Readers borrow the latest immutable snapshot;
/// writers await the actor's reply after the new snapshot is published.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the search auxiliary state.
	Snapshot: Latest<Arc<Snapshot>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,

	/// Async gate that orders write commands issued through this handle (and
	/// its clones). Never taken by readers.
	WriteGate: Arc<AsyncMutex<()>>,
}

impl Handle {
	/// Creates a handle whose snapshot has empty maps and the next search id
	/// set to 1.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `FeatureState::State::FeatureStateStateRow::default()`
	/// in synchronous tests). The actor starts lazily on the first async write.
	pub fn new() -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(Snapshot {
				ActiveSearches: Default::default(),

				SearchCancellationFlags: Default::default(),

				SearchIDCounter: 1,
			})),

			Actor: Arc::new(OnceCell::new()),

			WriteGate: Arc::new(AsyncMutex::new(())),
		}
	}

	/// Runs `Access` with the latest immutable snapshot.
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

	/// Returns the cooperative cancellation scope registered for `id`, when
	/// one is present. The walker polls the returned handle; the actor keeps
	/// owning the map entry and cancels the same scope on `Cancel`.
	pub fn CancellationFlag(&self, id: u64) -> Option<Cancellation> {
		self.Read(|Snapshot| Snapshot.SearchCancellationFlags.get(&id).cloned())
	}

	/// Whether an active task abort handle is registered for `id`.
	pub fn HasActive(&self, id: u64) -> bool {
		self.Read(|Snapshot| Snapshot.ActiveSearches.contains_key(&id))
	}

	/// The next search id that will be minted, read from the snapshot.
	pub fn CurrentSearchID(&self) -> u64 {
		self.Read(|Snapshot| Snapshot.SearchIDCounter)
	}

	/// Returns the current search-ID counter and increments it through the
	/// owning actor.
	///
	/// Returns `0` only when the actor is no longer accepting commands; the
	/// failure is logged.
	pub async fn NextID(&self) -> u64 {
		self.Dispatch(|reply| Command::NextID { reply }).await.unwrap_or(0)
	}

	/// Publishes the cooperative cancellation flag for `id` through the owning
	/// actor.
	pub async fn RegisterFlag(&self, id: u64, flag: Cancellation) {
		let _ = self
			.Dispatch(|reply| Command::RegisterFlag { id, flag, reply })
			.await;
	}

	/// Records the abort handle of the search task for `id` through the owning
	/// actor.
	pub async fn RegisterActive(&self, id: u64, handle: AbortHandle) {
		let _ = self
			.Dispatch(|reply| Command::RegisterActive { id, handle, reply })
			.await;
	}

	/// Removes the abort handle and the cancellation flag of `id` through the
	/// owning actor.
	pub async fn Finish(&self, id: u64) {
		let _ = self.Dispatch(|reply| Command::Finish { id, reply }).await;
	}

	/// Flips the cooperative cancellation flag and aborts the active task for
	/// `id` through the owning actor.
	pub async fn Cancel(&self, id: u64) -> CancelOutcome {
		self.Dispatch(|reply| Command::Cancel { id, reply })
			.await
			.unwrap_or_default()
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
				"search",
				"warn: [SearchReactor] search reactor is not accepting commands; \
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
						SearchReactor::new(Initial, self.Snapshot.clone()),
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