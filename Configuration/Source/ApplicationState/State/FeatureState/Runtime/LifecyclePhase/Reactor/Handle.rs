//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Reactor::Handle: Handle

/// Bounded capacity of the lifecycle reactor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the lifecycle-phase reactor.
///
/// Clones share the latest-value snapshot, the notify handle and the lazily
/// started actor handle. The current phase is never behind a blocking mutex:
/// the actor owns it once started and readers borrow the latest immutable
/// `Arc<Snapshot>`.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the lifecycle aggregate.
	Snapshot: Latest<Arc<Snapshot>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,

	/// Shared notify handle woken on every actual forward transition.
	Notify: Arc<Notify>,
}

impl Handle {
	/// Creates a handle whose snapshot is at the `Starting` phase.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `LifecyclePhase::RuntimeLifecyclePhaseRow::default()`
	/// in synchronous tests). The actor starts lazily on the first async write.
	pub fn new() -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(Snapshot::new(Starting))),

			Actor: Arc::new(OnceCell::new()),

			Notify: Arc::new(Notify::new()),
		}
	}

	/// Returns the shared `PhaseNotify` handle this reactor wakes on every
	/// actual forward transition.
	pub fn Notify(&self) -> Arc<Notify> { Arc::clone(&self.Notify) }

	/// Returns the current lifecycle phase from the latest immutable snapshot.
	pub fn Phase(&self) -> Phase {
		let Snapshot = self.Snapshot.borrow();

		Snapshot.Phase
	}

	/// Runs `Access` with the latest immutable lifecycle snapshot.
	///
	/// No mutex is taken and the snapshot is not cloned; the closure borrows
	/// the snapshot directly for its duration.
	pub fn Read<R>(&self, Access: impl FnOnce(&Snapshot) -> R) -> R {
		let Snapshot = self.Snapshot.borrow();

		Access({
			let Eliminated: &Snapshot = &*Snapshot;

			Eliminated
		})
	}

	/// Returns a cheap `Arc` clone of the latest snapshot.
	pub fn Snapshot(&self) -> Arc<Snapshot> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Advances the phase through the owning actor and awaits the reply sent
	/// after the new snapshot is published and waiters are woken.
	///
	/// Lower or equal phases are ignored by the actor.
	pub async fn SetPhase(&self, NewPhase: Phase) {
		let _ = self
			.Send(|reply| Command::SetPhase { new_phase: NewPhase, reply })
			.await;
	}

	/// Advances the phase through the owning actor and returns the applied
	/// transition, or `None` when the requested phase did not move forward.
	pub async fn Advance(&self, NewPhase: Phase) -> Option<Transition> {
		self.Send(|reply| Command::Advance { new_phase: NewPhase, reply })
			.await
			.flatten()
	}

	/// Sends one typed command to the already-started (or starting) actor and
	/// awaits its typed reply. Returns `None` when the actor is closed or
	/// drops the reply.
	async fn Send<T>(
		&self,

		Build: impl FnOnce(oneshot::Sender<T>) -> Command,
	) -> Option<T> {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor.send(Build(Reply)).await.is_err() {
			dev_log!(
				"lifecycle",
				"warn: [LifecyclePhaseState] Lifecycle reactor is not accepting \
				 commands; write skipped"
			);

			return None;
		}

		Applied.await.ok()
	}

	/// Returns the lifecycle actor handle, starting the actor on first use.
	async fn Actor(&self) -> &ReactorHandle<Command> {
		self.Actor
			.get_or_init(|| {
				async {
					// The actor's initial phase is this handle's snapshot at
					// start time. The task is detached: it ends when every
					// `ReactorHandle` clone is dropped and the mailbox closes.
					let Initial = self.Snapshot();

					let ActorNotify = Arc::clone(&self.Notify);

					let (Actor, _Task) = spawn(
						LifecycleReactor::new(
							Initial,
							self.Snapshot.clone(),
							ActorNotify,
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

use std::sync::Arc;

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use ::Reactor::Latest::Latest;
use tokio::sync::{Notify, OnceCell, oneshot};

use super::{
	Command::Command,
	LifecycleReactor::LifecycleReactor,
	Snapshot::Snapshot,
	Transition::Transition,
};
use crate::{
	ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Phase::LifecyclePhasePhaseType as Phase,
	Lifecycle::Starting,
	dev_log,
};
