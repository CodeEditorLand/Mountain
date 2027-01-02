//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::RealtimeUpdates::Handle: Handle

/// Bounded capacity of the real-time updates reactor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the real-time updates reactor.
///
/// Clones share the latest-value snapshot and the lazily started actor handle.
/// The aggregate itself is never behind a blocking mutex: the actor owns it
/// once started and readers borrow the latest immutable
/// `Arc<RealTimeUpdateManager>`.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the real-time updates aggregate.
	Snapshot: Latest<Arc<RealTimeUpdateManager>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first commands initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,
}

impl Handle {
	/// Creates a handle whose snapshot is the empty manager: no updates, no
	/// subscribers, an empty queue and `LastBroadcast` zero.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `WindAdvancedSync::new`). The actor starts lazily on
	/// the first command.
	pub fn new() -> Self {
		Self::WithState(RealTimeUpdateManager {
			LastBroadcast: 0,

			Subscribers: BBTreeMap::new(),

			UpdateQueue: Vec::new(),

			Updates: Vec::new(),
		})
	}

	/// Creates a handle whose snapshot is `Initial`.
	///
	/// Does not spawn a task; the actor starts lazily on the first command.
	pub(crate) fn WithState(Initial: RealTimeUpdateManager) -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(Initial)),

			Actor: Arc::new(OnceCell::new()),
		}
	}

	/// Runs `Access` with the latest immutable snapshot.
	///
	/// No mutex is taken and the aggregate is not cloned; the closure borrows
	/// the snapshot directly for its duration.
	pub fn Read<R>(
		&self,

		Access: impl FnOnce(&RealTimeUpdateManager) -> R,
	) -> R {
		let Snapshot = self.Snapshot.borrow();

		Access({
			let Eliminated: &RealTimeUpdateManager = &**Snapshot;

			Eliminated
		})
	}

	/// Returns a cheap `Arc` clone of the latest snapshot.
	pub fn Snapshot(&self) -> Arc<RealTimeUpdateManager> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Appends `subscriber` to `target`'s subscriber list through the owning
	/// actor.
	pub(crate) async fn SubscribeToUpdates(
		&self,

		target: String,

		subscriber: String,
	) {
		let _ = self
			.Request::<()>(|reply| {
				Command::SubscribeToUpdates { target, subscriber, reply }
			})
			.await;
	}

	/// Pushes `update` onto `UpdateQueue` and stamps `LastBroadcast` through
	/// the owning actor.
	pub(crate) async fn QueueUpdate(&self, update: RealTimeUpdate) {
		let _ = self
			.Request::<()>(|reply| Command::QueueUpdate { update, reply })
			.await;
	}

	/// Drains `UpdateQueue` through the owning actor and returns the drained
	/// updates in queue order.
	pub(crate) async fn TakePendingUpdates(&self) -> Vec<RealTimeUpdate> {
		self.Request::<Vec<RealTimeUpdate>>(|reply| {
			Command::TakePendingUpdates { reply }
		})
		.await
		.unwrap_or_default()
	}

	/// Sends one typed command to the already-started (or starting) actor and
	/// awaits its typed reply. Returns `None` when the actor is no longer
	/// accepting commands.
	async fn Request<T>(
		&self,

		Build: impl FnOnce(oneshot::Sender<T>) -> Command,
	) -> Option<T> {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor.send(Build(Reply)).await.is_err() {
			dev_log!(
				"ipc",
				"warn: [WindAdvancedSync] Real-time updates reactor is not \
				 accepting commands; write skipped"
			);

			return None;
		}

		Applied.await.ok()
	}

	/// Returns the real-time updates actor handle, starting the actor on first
	/// use.
	async fn Actor(&self) -> &ReactorHandle<Command> {
		self.Actor
			.get_or_init(|| {
				async {
					// The actor's initial state is this handle's snapshot at
					// start time. The task is detached: it ends when every
					// `ReactorHandle` clone is dropped and the mailbox closes.
					let Initial = self.Snapshot();

					let (Actor, _Task) = spawn(
						RealtimeUpdatesReactor::new(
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

use std::sync::Arc;

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use ::Reactor::Latest::Latest;
use tokio::sync::{OnceCell, oneshot};
use bbtree::unsync::BBTreeMap;

use super::{Command::Command, RealtimeUpdatesReactor::RealtimeUpdatesReactor};
use crate::{
	IPC::WindAdvancedSync::UI::{
		RealTimeUpdate::UIRealTimeUpdate as RealTimeUpdate,
		RealTimeUpdateManager::UIRealTimeUpdateManager as RealTimeUpdateManager,
	},
	dev_log,
};
