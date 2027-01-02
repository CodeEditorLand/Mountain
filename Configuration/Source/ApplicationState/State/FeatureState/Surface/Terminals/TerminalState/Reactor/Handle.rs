//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Reactor::Handle: Handle

/// Bounded capacity of the terminal registry actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the terminal registry reactor.
///
/// Clones share the latest-value snapshot, the lazily started actor handle and
/// the async write-ordering gate. The registry is never behind a blocking
/// mutex: the actor owns it once started and readers borrow the latest
/// immutable `Arc<Snapshot>`.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the terminal registry.
	Snapshot: Latest<Arc<Snapshot>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,

	/// Async gate that orders write commands issued through this handle (and
	/// its clones). Never taken by readers.
	WriteGate: Arc<AsyncMutex<()>>,
}

impl Handle {
	/// Creates a handle whose snapshot is an empty registry with the
	/// identifier counter at 1.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `TerminalState::default()` in synchronous tests). The
	/// actor starts lazily on the first async write.
	pub fn new() -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(Snapshot::new())),

			Actor: Arc::new(OnceCell::new()),

			WriteGate: Arc::new(AsyncMutex::new(())),
		}
	}

	/// Runs `Access` with the latest immutable snapshot.
	///
	/// No mutex is taken and the registry is not cloned; the closure borrows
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

	/// Inserts or replaces a terminal through the owning actor.
	pub async fn AddOrUpdate(&self, id: u64, terminal: TerminalStateDTO) {
		let _ = self
			.Dispatch(|reply| Command::AddOrUpdate { id, terminal, reply })
			.await;
	}

	/// Removes a terminal through the owning actor, returning the removed
	/// shared handle when it existed.
	pub async fn Remove(&self, id: u64) -> Option<Arc<TerminalStateDTO>> {
		self.Dispatch(|reply| Command::Remove { id, reply }).await.flatten()
	}

	/// Drops every active terminal through the owning actor.
	pub async fn Clear(&self) {
		let _ = self.Dispatch(|reply| Command::Clear { reply }).await;
	}

	/// Allocates the next terminal identifier through the owning actor.
	///
	/// Returns `0` only when the reactor is unavailable (closed or panicked);
	/// identifiers allocated normally start at 1.
	pub async fn AllocateIdentifier(&self) -> u64 {
		self.Dispatch(|reply| Command::AllocateIdentifier { reply })
			.await
			.unwrap_or(0)
	}

	/// Records a revived old-id to new-id mapping through the owning actor.
	pub async fn InsertRevivedID(&self, old: u64, new: u64) {
		let _ = self
			.Dispatch(|reply| Command::InsertRevivedID { old, new, reply })
			.await;
	}

	/// Pops a revived mapping through the owning actor.
	pub async fn PopRevivedID(&self, old: u64) -> Option<u64> {
		self.Dispatch(|reply| Command::PopRevivedID { old, reply })
			.await
			.flatten()
	}

	/// Installs an auto-reply rule through the owning actor.
	pub async fn InstallAutoReply(&self, rule: AutoReplyRule) {
		let _ = self
			.Dispatch(|reply| Command::InstallAutoReply { rule, reply })
			.await;
	}

	/// Clears every auto-reply rule through the owning actor.
	pub async fn ClearAutoReplies(&self) {
		let _ =
			self.Dispatch(|reply| Command::ClearAutoReplies { reply }).await;
	}

	/// Sets an existing terminal's title; reports whether it existed.
	pub async fn UpdateTitle(&self, id: u64, title: String) -> bool {
		self.Dispatch(|reply| Command::UpdateTitle { id, title, reply })
			.await
			.unwrap_or(false)
	}

	/// Sets an existing terminal's shell type; reports whether it existed.
	pub async fn UpdateShellType(
		&self,

		id: u64,

		shell_type: Option<String>,
	) -> bool {
		self.Dispatch(|reply| {
			Command::UpdateShellType { id, shell_type, reply }
		})
		.await
		.unwrap_or(false)
	}

	/// Sets an existing terminal's working directory; reports whether it
	/// existed.
	pub async fn UpdateCWD(&self, id: u64, cwd: Option<PathBuf>) -> bool {
		self.Dispatch(|reply| Command::UpdateCWD { id, cwd, reply })
			.await
			.unwrap_or(false)
	}

	/// Marks a terminal started and returns its identity plus replay bytes.
	pub async fn Start(&self, id: u64) -> Option<StartOutcome> {
		self.Dispatch(|reply| Command::Start { id, reply }).await.flatten()
	}

	/// Appends a pre-start output chunk or reports the started bit.
	pub async fn AppendOutput(&self, id: u64, chunk: Vec<u8>) -> Option<bool> {
		self.Dispatch(|reply| Command::AppendOutput { id, chunk, reply })
			.await
			.flatten()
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
				"terminal",
				"warn: [TerminalState] Terminal registry reactor is not \
				 accepting commands; write skipped"
			);

			return None;
		}

		Applied.await.ok()
	}

	/// Returns the aggregate's actor handle, starting the actor on first use.
	async fn Actor(&self) -> &ReactorHandle<Command> {
		self.Actor
			.get_or_init(|| {
				async {
					// The actor's initial state is this handle's snapshot at
					// start time. The task is detached: it ends when every
					// `ReactorHandle` clone is dropped and the mailbox closes.
					let Initial = self.Snapshot();

					let (Actor, _Task) = spawn(
						TerminalRegistryReactor::new(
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

use std::{path::PathBuf, sync::Arc};

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use ::Reactor::Latest::Latest;
use tokio::sync::{Mutex as AsyncMutex, OnceCell, oneshot};

use super::{
	Command::Command,
	Snapshot::ReactorSnapshotRowType as Snapshot,
	StartOutcome::ReactorStartOutcome as StartOutcome,
	TerminalRegistryReactor::TerminalRegistryReactor,
};
use crate::ApplicationState::{
	DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
	State::FeatureState::Surface::Terminals::AutoReplyRule::TerminalsAutoReplyRule as AutoReplyRule,
};
use crate::dev_log;
