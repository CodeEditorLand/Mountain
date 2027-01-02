//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::Reactor::Handle: Handle

use std::sync::Arc;

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use ::Reactor::Latest::Latest;
use bbtree::unsync::BBTreeSet;
use tokio::sync::{Mutex as AsyncMutex, OnceCell, oneshot};

use super::{Command::Command, WorkingCopyReactor::WorkingCopyReactor};

/// Bounded capacity of the working-copy actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the dirty working-copy reactor.
///
/// Clones share the latest-value snapshot, the lazily started actor handle and
/// the async write-ordering gate. The dirty set is never behind a blocking
/// mutex: the actor owns the set once started and readers borrow the latest
/// immutable `Arc<BBTreeSet<String>>` snapshot.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the dirty-URI set.
	Snapshot: Latest<Arc<BBTreeSet<String>>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,

	/// Async gate that orders write requests issued through this handle (and
	/// its clones). Never taken by readers.
	WriteGate: Arc<AsyncMutex<()>>,
}

impl Handle {
	/// Creates a handle whose snapshot is an empty dirty-URI set.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `WorkingCopy::default()` in synchronous tests). The
	/// actor starts lazily on the first async write.
	pub fn new() -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(BBTreeSet::new())),

			Actor: Arc::new(OnceCell::new()),

			WriteGate: Arc::new(AsyncMutex::new(())),
		}
	}

	/// Returns a cheap `Arc` clone of the latest immutable snapshot.
	pub fn Snapshot(&self) -> Arc<BBTreeSet<String>> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Whether the latest snapshot contains `uri`.
	pub fn contains(&self, uri: &str) -> bool {
		let Snapshot = self.Snapshot.borrow();

		let Set: &BBTreeSet<String> = &**Snapshot;

		Set.contains(uri)
	}

	/// Number of entries in the latest snapshot.
	pub fn len(&self) -> usize {
		let Snapshot = self.Snapshot.borrow();

		let Set: &BBTreeSet<String> = &**Snapshot;

		Set.len()
	}

	/// Whether the latest snapshot is empty.
	pub fn is_empty(&self) -> bool {
		let Snapshot = self.Snapshot.borrow();

		let Set: &BBTreeSet<String> = &**Snapshot;

		Set.is_empty()
	}

	/// Marks `uri` dirty or clean through the owning actor and awaits the
	/// reply sent after the new snapshot is published.
	pub async fn set_dirty(&self, uri: &str, dirty: bool) {
		let _Gate = self.WriteGate.lock().await;

		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor
			.send(Command::SetDirty {
				uri: uri.to_owned(),
				dirty,
				reply: Reply,
			})
			.await
			.is_err()
		{
			dev_log!(
				"workingcopy",
				"warn: [WorkingCopyState] Working-copy reactor is not \
				 accepting commands; set-dirty skipped"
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
					// The actor's initial state is this handle's snapshot at
					// start time. The task is detached: it ends when every
					// `ReactorHandle` clone is dropped and the mailbox closes.
					let Initial = self.Snapshot();

					let (Actor, _Task) = spawn(
						WorkingCopyReactor::new(Initial, self.Snapshot.clone()),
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