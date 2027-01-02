//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::PendingHandle: Handle

/// Bounded capacity of the pending-request actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the pending DAP request reactor.
///
/// Clones share the latest-value snapshot and the lazily started actor handle.
/// The pending senders live only inside the actor after `Register`; readers
/// borrow the latest immutable `Arc<PendingSnapshot>` of pending ids.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the pending ids and next sequence.
	Snapshot: Latest<Arc<PendingSnapshot>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<PendingCommand>>>,
}

impl Handle {
	/// Creates a handle whose snapshot has no pending requests and whose next
	/// sequence is `1`.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `DebugState::default()` in synchronous tests). The
	/// actor starts lazily on the first async command.
	pub fn new() -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(PendingSnapshot {
				PendingDAPRequests: BBTreeSet::new(),

				NextDAPSeq: 1,
			})),

			Actor: Arc::new(OnceCell::new()),
		}
	}

	/// Runs `Access` with the latest immutable pending snapshot.
	///
	/// No mutex is taken and the snapshot is not cloned; the closure borrows
	/// it directly for its duration.
	pub fn Read<R>(&self, Access: impl FnOnce(&PendingSnapshot) -> R) -> R {
		let Snapshot = self.Snapshot.borrow();

		Access({
			let Eliminated: &PendingSnapshot = &*Snapshot;

			Eliminated
		})
	}

	/// Returns a cheap `Arc` clone of the latest pending snapshot.
	pub fn Snapshot(&self) -> Arc<PendingSnapshot> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Allocates the next DAP request sequence through the owning actor and
	/// awaits the allocated value.
	pub async fn NextSequence(&self) -> u64 {
		let Actor = self.Actor().await;

		let (Reply, Answer) = oneshot::channel();

		if Actor
			.send(PendingCommand::NextSequence { reply: Reply })
			.await
			.is_err()
		{
			dev_log!(
				"debug",
				"warn: [DebugState] Pending DAP reactor is not accepting \
				 commands; sequence allocation skipped"
			);

			return self.Snapshot().NextDAPSeq;
		}

		Answer.await.unwrap_or_else(|_| self.Snapshot().NextDAPSeq)
	}

	/// Transfers `sender` into the owning actor under `seq` and awaits the
	/// reply sent after the new pending-id snapshot is published.
	pub async fn Register(&self, seq: u64, sender: oneshot::Sender<Value>) {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor
			.send(PendingCommand::Register { seq, sender, reply: Reply })
			.await
			.is_err()
		{
			dev_log!(
				"debug",
				"warn: [DebugState] Pending DAP reactor is not accepting \
				 commands; register pending request skipped"
			);

			return;
		}

		let _ = Applied.await;
	}

	/// Removes `seq` through the owning actor and sends `message` to its
	/// waiter, returning whether a waiter existed and accepted it.
	pub async fn Resolve(&self, seq: u64, message: Value) -> bool {
		let Actor = self.Actor().await;

		let (Reply, Answer) = oneshot::channel();

		if Actor
			.send(PendingCommand::Resolve { seq, message, reply: Reply })
			.await
			.is_err()
		{
			dev_log!(
				"debug",
				"warn: [DebugState] Pending DAP reactor is not accepting \
				 commands; resolve pending request skipped"
			);

			return false;
		}

		Answer.await.unwrap_or(false)
	}

	/// Drops the pending request for `seq` through the owning actor and
	/// awaits the reply sent after the new pending-id snapshot is published.
	pub async fn Cancel(&self, seq: u64) {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor
			.send(PendingCommand::Cancel { seq, reply: Reply })
			.await
			.is_err()
		{
			dev_log!(
				"debug",
				"warn: [DebugState] Pending DAP reactor is not accepting \
				 commands; cancel pending request skipped"
			);

			return;
		}

		let _ = Applied.await;
	}

	/// Returns the actor handle, starting the actor on first use.
	async fn Actor(&self) -> &ReactorHandle<PendingCommand> {
		self.Actor
			.get_or_init(|| {
				async {
					// The actor's initial state is this handle's snapshot at
					// start time. The task is detached: it ends when every
					// `ReactorHandle` clone is dropped and the mailbox closes.
					let Initial = self.Snapshot();

					let (Actor, _Task) = spawn(
						PendingReactor::new(Initial, self.Snapshot.clone()),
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
use serde_json::Value;
use bbtree::unsync::BBTreeSet;
use tokio::sync::{OnceCell, oneshot};

use super::{
	PendingCommand::PendingCommand,
	PendingReactor::PendingReactor,
	PendingSnapshot::PendingSnapshot,
};
use crate::dev_log;
