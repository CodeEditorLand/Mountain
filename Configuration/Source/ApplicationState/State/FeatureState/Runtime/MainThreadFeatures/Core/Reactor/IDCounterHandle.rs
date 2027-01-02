//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::IDCounterHandle: Handle

/// Bounded capacity of one counter actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to one MainThread ID counter reactor.
///
/// Clones share the latest-value snapshot, the lazily started actor handle and
/// the async write-ordering gate. `Peek` reads the latest snapshot
/// synchronously; `Next` is the typed async write returning the minted value.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable counter snapshot.
	Snapshot: Latest<Arc<u64>>,

	/// Handle to the started actor. Shared across clones through `Arc` so
	/// concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,

	/// Async gate that orders `Next` commands issued through this handle (and
	/// its clones). Never taken by readers.
	WriteGate: Arc<AsyncMutex<()>>,
}

impl Default for Handle {
	/// A default counter starts at zero, matching the default
	/// `Core::IDCounter::CoreIDCounterRow` (`AtomicU64::default()`).
	fn default() -> Self { Self::new(0) }
}

impl Handle {
	/// Creates a counter starting at `Start`.
	///
	/// Outside a Tokio runtime this spawns nothing, so it is safe to call from
	/// synchronous tests and `Default`; the actor starts lazily on the first
	/// async `Next`. Inside a Tokio runtime the actor starts immediately.
	pub fn new(Start: u64) -> Self {
		let Handle = Self {
			Snapshot: Latest::new(Arc::new(Start)),

			Actor: Arc::new(OnceCell::new()),

			WriteGate: Arc::new(AsyncMutex::new(())),
		};

		Handle.EnsureActorSync();

		Handle
	}

	/// Returns the current value without incrementing.
	pub fn Peek(&self) -> u64 {
		let Snapshot = self.Snapshot.borrow();

		**Snapshot
	}

	/// Returns the current value and increments the counter through the owning
	/// actor, awaiting the reply after the new snapshot has been published.
	pub async fn Next(&self) -> u64 {
		self.Dispatch(|reply| Command::Next { reply })
			.await
			.unwrap_or_else(|| self.Peek())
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
			IDCounterReactor::new(
				{
					let Snapshot = self.Snapshot.borrow();

					Arc::clone(&*Snapshot)
				},
				ActorSnapshot,
			),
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
				"warn: [MainThreadFeatures] ID counter reactor is not \
				 accepting commands; write skipped"
			);

			return None;
		}

		Applied.await.ok()
	}

	/// Returns the counter's actor handle, starting the actor on first use.
	async fn Actor(&self) -> &ReactorHandle<Command> {
		self.Actor
			.get_or_init(|| {
				async {
					// The actor's initial state is this handle's snapshot at
					// start time. The task is detached: it ends when every
					// `ReactorHandle` clone is dropped and the mailbox closes.
					let Initial = {
						let Snapshot = self.Snapshot.borrow();

						Arc::clone(&*Snapshot)
					};

					let (Actor, _Task) = spawn(
						IDCounterReactor::new(Initial, self.Snapshot.clone()),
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

use super::{IDCounterCommand::Command, IDCounterReactor::IDCounterReactor};
use crate::dev_log;
