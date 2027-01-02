//! # LibraryMountain::ApplicationState::State::UIState::Reactor::Handle: Handle

/// Bounded capacity of the UIState actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the UIState pending-request reactor.
///
/// Clones share the latest-value id snapshot and the lazily started actor
/// handle. The pending senders are never behind a blocking mutex: the actor
/// owns the map once started and readers borrow the latest immutable
/// `Arc<BBTreeSet<String>>` snapshot.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the pending request ids.
	Snapshot: Latest<Arc<BBTreeSet<String>>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,
}

impl Handle {
	/// Creates a handle whose snapshot is an empty id set.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `UIState::default()` in synchronous tests). The actor
	/// starts lazily on the first async write.
	pub fn new() -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(BBTreeSet::new())),

			Actor: Arc::new(OnceCell::new()),
		}
	}

	/// Runs `Access` with the latest immutable id snapshot.
	///
	/// No mutex is taken and the snapshot is not cloned; the closure borrows
	/// it directly for its duration.
	pub fn Read<R>(&self, Access: impl FnOnce(&BBTreeSet<String>) -> R) -> R {
		let Snapshot = self.Snapshot.borrow();

		Access({
			let Eliminated: &BBTreeSet<String> = &*Snapshot;

			Eliminated
		})
	}

	/// Returns a cheap `Arc` clone of the latest id snapshot.
	pub fn Snapshot(&self) -> Arc<BBTreeSet<String>> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Transfers `sender` into the owning actor under `id` and awaits the
	/// reply sent after the new id snapshot is published.
	pub async fn Add(
		&self,

		id: String,

		sender: oneshot::Sender<Result<Value, Error_Common::ErrorCommon>>,
	) {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor.send(Command::Add { id, sender, reply: Reply }).await.is_err()
		{
			dev_log!(
				"window",
				"warn: [UIState] Pending request reactor is not accepting \
				 commands; add skipped"
			);

			return;
		}

		let _ = Applied.await;
	}

	/// Removes `id` through the owning actor and awaits the reply carrying its
	/// sender, or `None` when the id is absent.
	pub async fn Remove(
		&self,

		id: &str,
	) -> Option<oneshot::Sender<Result<Value, Error_Common::ErrorCommon>>> {
		let Actor = self.Actor().await;

		let (Reply, Answer) = oneshot::channel();

		if Actor
			.send(Command::Remove { id: id.to_string(), reply: Reply })
			.await
			.is_err()
		{
			dev_log!(
				"window",
				"warn: [UIState] Pending request reactor is not accepting \
				 commands; remove skipped"
			);

			return None;
		}

		Answer.await.ok().flatten()
	}

	/// Drops every pending sender through the owning actor and awaits the
	/// reply sent after the empty id snapshot is published.
	pub async fn ClearAll(&self) {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor.send(Command::ClearAll { reply: Reply }).await.is_err() {
			dev_log!(
				"window",
				"warn: [UIState] Pending request reactor is not accepting \
				 commands; clear skipped"
			);

			return;
		}

		let _ = Applied.await;
	}

	/// Returns the actor handle, starting the actor on first use.
	async fn Actor(&self) -> &ReactorHandle<Command> {
		self.Actor
			.get_or_init(|| {
				async {
					// The task is detached: it ends when every `ReactorHandle`
					// clone is dropped and the mailbox closes.
					let ActorSnapshot = self.Snapshot.clone();

					let (Actor, _Task) = spawn(
						UIStateReactor::new(ActorSnapshot),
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
use bbtree::unsync::BBTreeSet;
use serde_json::Value;
use tokio::sync::{OnceCell, oneshot};
use Common::Error::Common as Error_Common;

use super::{Command::Command, UIStateReactor::UIStateReactor};
use crate::dev_log;
