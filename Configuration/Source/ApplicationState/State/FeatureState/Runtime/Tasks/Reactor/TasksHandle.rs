//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::Reactor::TasksHandle: TasksHandle

/// Bounded capacity of the task registry actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the task registry's reactor.
///
/// Clones share the latest-value snapshot and the lazily started actor handle.
/// The registry maps and counter are never behind a blocking mutex: the actor
/// owns them once started and readers borrow the latest immutable
/// `Arc<TasksSnapshot>` snapshot.
#[derive(Clone)]
pub struct TasksHandle {
	/// Latest immutable snapshot of the actor-owned read state.
	Snapshot: Latest<Arc<TasksSnapshot>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,
}

impl TasksHandle {
	/// Creates a handle whose snapshot has empty maps.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `Tasks::RuntimeTasksRow::default()` in synchronous
	/// tests). The actor starts lazily on the first async write.
	pub fn new() -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(TasksSnapshot::default())),

			Actor: Arc::new(OnceCell::new()),
		}
	}

	/// Runs `Access` with the latest immutable task registry snapshot.
	///
	/// No mutex is taken and the snapshot is not cloned; the closure borrows
	/// it directly for its duration.
	pub fn Read<R>(&self, Access: impl FnOnce(&TasksSnapshot) -> R) -> R {
		let Snapshot = self.Snapshot.borrow();

		Access({
			let Eliminated: &TasksSnapshot = &**Snapshot;

			Eliminated
		})
	}

	/// Returns a cheap `Arc` clone of the latest snapshot.
	pub fn Snapshot(&self) -> Arc<TasksSnapshot> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Reserves the next unique run-ID through the owning actor and awaits the
	/// pre-increment value.
	///
	/// Returns `0` only when the actor is no longer accepting commands (for
	/// example during shutdown); the failure is logged.
	pub async fn NextID(&self) -> u64 {
		self.Send(|reply| Command::NextID { reply }).await.unwrap_or(0)
	}

	/// Inserts or replaces an execution through the owning actor and awaits
	/// the reply sent after the new snapshot is published.
	pub async fn Insert(&self, id: u64, definition: Value) {
		let _ =
			self.Send(|reply| Command::Insert { id, definition, reply }).await;
	}

	/// Removes an execution through the owning actor and awaits the reply sent
	/// after the new snapshot is published.
	pub async fn Remove(&self, id: u64) {
		let _ = self.Send(|reply| Command::Remove { id, reply }).await;
	}

	/// Marks an execution as ended (with bounded pruning) through the owning
	/// actor and awaits the reply sent after the new snapshot is published.
	pub async fn Finish(&self, id: u64, exit_code: Option<i64>) {
		let _ =
			self.Send(|reply| Command::Finish { id, exit_code, reply }).await;
	}

	/// Updates an existing execution's state through the owning actor and
	/// awaits the reply sent after the new snapshot is published.
	pub async fn SetState(&self, id: u64, state: &str) {
		let state = state.to_string();

		let _ = self.Send(|reply| Command::SetState { id, state, reply }).await;
	}

	/// Stores a task definition (with bounded pruning) through the owning actor
	/// and awaits the reply sent after the new snapshot is published.
	pub async fn StoreTask(&self, id: u64, definition: Value) {
		let _ = self
			.Send(|reply| Command::StoreTask { id, definition, reply })
			.await;
	}

	/// Registers a task provider through the owning actor and awaits the reply
	/// sent after the new snapshot is published.
	pub async fn RegisterProvider(&self, handle: u32, task_type: &str) {
		let task_type = task_type.to_string();

		let _ = self
			.Send(|reply| {
				Command::RegisterProvider { handle, task_type, reply }
			})
			.await;
	}

	/// Unregisters a task provider through the owning actor and awaits the
	/// reply sent after the new snapshot is published.
	pub async fn UnregisterProvider(&self, handle: u32) {
		let _ = self
			.Send(|reply| Command::UnregisterProvider { handle, reply })
			.await;
	}

	/// Remembers a task signature through the owning actor and awaits the reply
	/// sent after the new snapshot is published.
	pub async fn RememberTaskSignature(&self, signature: String, id: u64) {
		let _ = self
			.Send(|reply| {
				Command::RememberTaskSignature { signature, id, reply }
			})
			.await;
	}

	/// Prunes ended executions through the owning actor and awaits the reply
	/// sent after any new snapshot is published.
	pub async fn PruneEndedExecutions(&self) {
		let _ =
			self.Send(|reply| Command::PruneEndedExecutions { reply }).await;
	}

	/// Prunes task definitions through the owning actor and awaits the reply
	/// sent after any new snapshot is published.
	pub async fn PruneTaskDefinitions(&self) {
		let _ =
			self.Send(|reply| Command::PruneTaskDefinitions { reply }).await;
	}

	/// Returns the task actor handle, starting the actor on first use.
	async fn Actor(&self) -> &ReactorHandle<Command> {
		self.Actor
			.get_or_init(|| {
				async {
					// The actor's initial state is this handle's snapshot at
					// start time. The task is detached: it ends when every
					// `ReactorHandle` clone is dropped and the mailbox closes.
					let Initial = self.Snapshot();

					let (Actor, _Task) = spawn(
						TasksReactor::new(Initial, self.Snapshot.clone()),
						CommandCapacity,
						|_Event: ()| {},
					);

					Actor
				}
			})
			.await
	}

	/// Sends one command to the already-started (or starting) actor and waits
	/// for its reply. Returns `None` when the actor is closed or drops the
	/// reply.
	async fn Send<T>(
		&self,

		Build: impl FnOnce(oneshot::Sender<T>) -> Command,
	) -> Option<T> {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor.send(Build(Reply)).await.is_err() {
			dev_log!(
				"task",
				"warn: [TaskExecutionState] Task reactor is not accepting \
				 commands; write skipped"
			);

			return None;
		}

		Applied.await.ok()
	}
}

use std::sync::Arc;

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use ::Reactor::Latest::Latest;
use serde_json::Value;
use tokio::sync::{OnceCell, oneshot};

use super::{
	Command::Command,
	TasksReactor::TasksReactor,
	TasksSnapshot::TasksSnapshot,
};
use crate::dev_log;
