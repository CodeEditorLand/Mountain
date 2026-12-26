//! # LibraryMountain::ApplicationState::State::FeatureState::State::SCMHandleCounter::Handle: Handle

use std::sync::Arc;

use ::Reactor::{
	Actor::{ReactorHandle, spawn},
	Latest,
};
use tokio::sync::{Mutex as AsyncMutex, OnceCell, oneshot};

use super::{
	Command::Command,
	Reactor::SCMHandleCounterReactor,
	Snapshot::Snapshot,
};

/// Bounded capacity of the counter actor's command mailbox.
pub(super) const CommandCapacity:usize = 64;

/// Cheaply cloneable handle to the source-control provider handle counter
/// reactor.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the counter.
	Snapshot:Latest<Arc<Snapshot>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor:Arc<OnceCell<ReactorHandle<Command>>>,

	/// Async gate that orders write commands issued through this handle (and
	/// its clones). Never taken by readers.
	WriteGate:Arc<AsyncMutex<()>>,
}

impl Handle {
	/// Creates a handle whose snapshot holds counter value 1.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `FeatureState::State::Struct::default()` in
	/// synchronous tests). The actor starts lazily on the first async write.
	pub fn new() -> Self {
		Self {
			Snapshot:Latest::new(Arc::new(Snapshot { SCMHandleCounter:1 })),

			Actor:Arc::new(OnceCell::new()),

			WriteGate:Arc::new(AsyncMutex::new(())),
		}
	}

	/// Runs `Access` with the latest immutable snapshot.
	pub fn Read<R>(&self, Access:impl FnOnce(&Snapshot) -> R) -> R {
		let Current = self.Snapshot.borrow();

		Access({
			let Eliminated:&Snapshot = &**Current;

			Eliminated
		})
	}

	/// Returns a cheap `Arc` clone of the latest immutable snapshot.
	pub fn Snapshot(&self) -> Arc<Snapshot> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Returns the next handle value that will be minted, read from the
	/// snapshot.
	pub fn Current(&self) -> u32 {
		self.Read(|Snapshot| Snapshot.SCMHandleCounter)
	}

	/// Returns the current handle counter value and increments it through the
	/// owning actor.
	///
	/// Returns `0` only when the actor is no longer accepting commands; the
	/// failure is logged.
	pub async fn NextHandle(&self) -> u32 {
		self.Dispatch(|reply| Command::NextHandle { reply }).await.unwrap_or(0)
	}

	/// Serializes one write through the ordering gate, sends the command built
	/// from `Build` to the actor, and waits for its reply.
	///
	/// Returns `None` when the actor is not accepting commands (closed) or the
	/// reply channel was dropped.
	async fn Dispatch<R>(
		&self,

		Build:impl FnOnce(oneshot::Sender<R>) -> Command,
	) -> Option<R>
	where
		R: Send + 'static, {
		let _Gate = self.WriteGate.lock().await;

		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor.send(Build(Reply)).await.is_err() {
			dev_log!(
				"extensions",
				"warn: [SCMHandleCounter] counter reactor is not accepting \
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
						SCMHandleCounterReactor::new(
							Initial,
							self.Snapshot.clone(),
						),
						CommandCapacity,
						|_Event:()| {},
					);

					Actor
				}
			})
			.await
	}
}

use crate::dev_log;
