//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Reactor::Handle: Handle

/// Bounded capacity of the navigation-history reactor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the navigation-history reactor.
///
/// Clones share the latest-value snapshot and the lazily started actor handle.
/// Navigation history itself is never behind a blocking mutex: the actor owns
/// the aggregate once started and readers borrow the latest immutable
/// `Arc<Snapshot>`.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the navigation-history aggregate.
	Snapshot: Latest<Arc<Snapshot>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,
}

impl Handle {
	/// Creates a handle whose snapshot is the empty navigation history.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `NavigationHistoryState::default()` in synchronous
	/// tests). The actor starts lazily on the first async write.
	pub fn new() -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(Snapshot::new())),

			Actor: Arc::new(OnceCell::new()),
		}
	}

	/// Runs `Access` with the latest immutable snapshot.
	///
	/// No mutex is taken and the aggregate is not cloned; the closure borrows
	/// the snapshot directly for its duration.
	pub fn Read<R>(&self, Access: impl FnOnce(&Snapshot) -> R) -> R {
		let Snapshot = self.Snapshot.borrow();

		Access({
			let Eliminated: &Snapshot = &**Snapshot;

			Eliminated
		})
	}

	/// Returns a cheap `Arc` clone of the latest snapshot.
	pub fn Snapshot(&self) -> Arc<Snapshot> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Pushes a URI onto the navigation stack through the owning actor.
	pub(crate) async fn Push(&self, URI: String) {
		let _ =
			self.Request::<()>(|reply| Command::Push { uri: URI, reply }).await;
	}

	/// Moves the history cursor one entry back through the owning actor and
	/// returns the URI now active, or `None` when already at the beginning or
	/// the actor is no longer accepting commands.
	pub(crate) async fn GoBack(&self) -> Option<String> {
		self.Request::<Option<String>>(|reply| Command::GoBack { reply })
			.await
			.unwrap_or(None)
	}

	/// Moves the history cursor one entry forward through the owning actor and
	/// returns the URI now active, or `None` when already at the end or the
	/// actor is no longer accepting commands.
	pub(crate) async fn GoForward(&self) -> Option<String> {
		self.Request::<Option<String>>(|reply| Command::GoForward { reply })
			.await
			.unwrap_or(None)
	}

	/// Clears the navigation stack through the owning actor.
	pub(crate) async fn Clear(&self) {
		let _ = self.Request::<()>(|reply| Command::Clear { reply }).await;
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
				"history",
				"warn: [NavigationHistoryState] Navigation history reactor is \
				 not accepting commands; write skipped"
			);

			return None;
		}

		Applied.await.ok()
	}

	/// Returns the navigation-history actor handle, starting the actor on first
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
						NavigationHistoryReactor::new(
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

use super::{
	Command::Command,
	NavigationHistoryReactor::NavigationHistoryReactor,
	Snapshot::ReactorSnapshotRowType as Snapshot,
};
use crate::dev_log;
