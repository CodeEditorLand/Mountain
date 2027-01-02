//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::Reactor::Handle: Handle

/// Bounded capacity of the keybinding reactor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the keybinding-state reactor.
///
/// Clones share the latest-value snapshot and the lazily started actor handle.
/// Keybinding state itself is never behind a blocking mutex: the actor owns the
/// aggregate once started and readers borrow the latest immutable
/// `Arc<Snapshot>`.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the keybinding aggregate.
	Snapshot: Latest<Arc<Snapshot>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,
}

impl Handle {
	/// Creates a handle whose snapshot is the empty keybinding aggregate.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `KeybindingState::default()` in synchronous tests).
	/// The actor starts lazily on the first async write.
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

	/// Registers a dynamic keybinding with no source through the owning actor.
	pub(crate) async fn AddKeybinding(
		&self,

		CommandID: String,

		Keybinding: String,

		When: Option<String>,
	) {
		let _ = self
			.Request::<()>(|reply| {
				Command::AddKeybinding {
					command_id: CommandID,
					keybinding: Keybinding,
					when: When,
					reply,
				}
			})
			.await;
	}

	/// Registers a dynamic keybinding owned by a source through the owning
	/// actor.
	pub(crate) async fn AddKeybindingFromSource(
		&self,

		CommandID: String,

		Keybinding: String,

		When: Option<String>,

		Source: String,
	) {
		let _ = self
			.Request::<()>(|reply| {
				Command::AddKeybindingFromSource {
					command_id: CommandID,
					keybinding: Keybinding,
					when: When,
					source: Source,
					reply,
				}
			})
			.await;
	}

	/// Removes every entry for a command through the owning actor.
	pub(crate) async fn RemoveKeybinding(&self, CommandID: &str) {
		let CommandID = CommandID.to_owned();

		let _ = self
			.Request::<()>(|reply| {
				Command::RemoveKeybinding { command_id: CommandID, reply }
			})
			.await;
	}

	/// Removes every entry registered by a source through the owning actor and
	/// returns the removed count (or `0` when the actor is no longer accepting
	/// commands).
	pub(crate) async fn RemoveKeybindingsBySource(
		&self,

		Source: &str,
	) -> usize {
		let Source = Source.to_owned();

		self.Request::<usize>(|reply| {
			Command::RemoveKeybindingsBySource { source: Source, reply }
		})
		.await
		.unwrap_or(0)
	}

	/// Caches a resolved rule list through the owning actor.
	pub(crate) async fn SetResolvedCache(
		&self,

		Stamp: ResolvedKeybindingStamp,

		Rules: serde_json::Value,
	) {
		let _ = self
			.Request::<()>(|reply| {
				Command::SetResolvedCache { stamp: Stamp, rules: Rules, reply }
			})
			.await;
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
				"keybinding",
				"warn: [KeybindingState] Keybinding reactor is not accepting \
				 commands; write skipped"
			);

			return None;
		}

		Applied.await.ok()
	}

	/// Returns the keybinding actor handle, starting the actor on first use.
	async fn Actor(&self) -> &ReactorHandle<Command> {
		self.Actor
			.get_or_init(|| {
				async {
					// The actor's initial state is this handle's snapshot at
					// start time. The task is detached: it ends when every
					// `ReactorHandle` clone is dropped and the mailbox closes.
					let Initial = self.Snapshot();

					let (Actor, _Task) = spawn(
						KeybindingsReactor::new(Initial, self.Snapshot.clone()),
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
	KeybindingsReactor::KeybindingsReactor,
	Snapshot::ReactorSnapshotRowType as Snapshot,
};

use crate::{
	ApplicationState::State::FeatureState::Editor::Keybindings::ResolvedKeybindingStamp::KeybindingsResolvedKeybindingStamp as ResolvedKeybindingStamp,
	dev_log,
};
