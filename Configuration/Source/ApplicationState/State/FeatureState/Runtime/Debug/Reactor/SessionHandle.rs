//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::SessionHandle: Handle

/// Bounded capacity of the session actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the debug session/breakpoint reactor.
///
/// Clones share the latest-value snapshot and the lazily started actor handle.
/// The session maps are never behind a blocking mutex: the actor owns them
/// once started and readers borrow the latest immutable
/// `Arc<SessionSnapshot>` snapshot.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the session/breakpoint state.
	Snapshot: Latest<Arc<SessionSnapshot>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<SessionCommand>>>,
}

impl Handle {
	/// Creates a handle whose snapshot is empty.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `DebugState::default()` in synchronous tests). The
	/// actor starts lazily on the first async write.
	pub fn new() -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(SessionSnapshot {
				DebugSessions: BBTreeMap::new(),

				DebugAdapterHandles: BBTreeMap::new(),

				Breakpoints: BBTreeMap::new(),

				ActiveDebugSessionID: None,

				ActiveStackItem: None,

				DebugConsoles: BBTreeMap::new(),
			})),

			Actor: Arc::new(OnceCell::new()),
		}
	}

	/// Runs `Access` with the latest immutable session snapshot.
	///
	/// No mutex is taken and the snapshot is not cloned; the closure borrows
	/// it directly for its duration.
	pub fn Read<R>(&self, Access: impl FnOnce(&SessionSnapshot) -> R) -> R {
		let Snapshot = self.Snapshot.borrow();

		Access({
			let Eliminated: &SessionSnapshot = &*Snapshot;

			Eliminated
		})
	}

	/// Returns a cheap `Arc` clone of the latest session snapshot.
	pub fn Snapshot(&self) -> Arc<SessionSnapshot> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Registers `entry`, focuses its session id and clears the focused stack
	/// item, then awaits the reply sent after the snapshot is published.
	pub async fn RegisterSession(&self, entry: DebugSessionEntry) {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor
			.send(SessionCommand::RegisterSession { entry, reply: Reply })
			.await
			.is_err()
		{
			dev_log!(
				"debug",
				"warn: [DebugState] Session reactor is not accepting commands; \
				 register session skipped"
			);

			return;
		}

		let _ = Applied.await;
	}

	/// Removes the session under `session_id` and awaits the reply carrying
	/// the removed entry, or `None` when the session was absent.
	pub async fn UnregisterSession(
		&self,

		session_id: &str,
	) -> Option<DebugSessionEntry> {
		let Actor = self.Actor().await;

		let (Reply, Answer) = oneshot::channel();

		if Actor
			.send(SessionCommand::UnregisterSession {
				session_id: session_id.to_string(),

				reply: Reply,
			})
			.await
			.is_err()
		{
			dev_log!(
				"debug",
				"warn: [DebugState] Session reactor is not accepting commands; \
				 unregister session skipped"
			);

			return None;
		}

		Answer.await.ok().flatten()
	}

	/// Records the ext-host adapter handle for `session_id` and awaits the
	/// reply sent after the snapshot is published.
	pub async fn RegisterAdapterHandle(&self, session_id: &str, handle: u32) {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor
			.send(SessionCommand::RegisterAdapterHandle {
				session_id: session_id.to_string(),

				handle,

				reply: Reply,
			})
			.await
			.is_err()
		{
			dev_log!(
				"debug",
				"warn: [DebugState] Session reactor is not accepting commands; \
				 register adapter handle skipped"
			);

			return;
		}

		let _ = Applied.await;
	}

	/// Removes and returns the ext-host adapter handle for `session_id`.
	pub async fn UnregisterAdapterHandle(
		&self,

		session_id: &str,
	) -> Option<u32> {
		let Actor = self.Actor().await;

		let (Reply, Answer) = oneshot::channel();

		if Actor
			.send(SessionCommand::UnregisterAdapterHandle {
				session_id: session_id.to_string(),

				reply: Reply,
			})
			.await
			.is_err()
		{
			dev_log!(
				"debug",
				"warn: [DebugState] Session reactor is not accepting commands; \
				 unregister adapter handle skipped"
			);

			return None;
		}

		Answer.await.ok().flatten()
	}

	/// Inserts or replaces breakpoints and awaits the reply sent after the
	/// snapshot is published.
	pub async fn AddBreakpoints(&self, entries: Vec<BreakpointEntry>) {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor
			.send(SessionCommand::AddBreakpoints { entries, reply: Reply })
			.await
			.is_err()
		{
			dev_log!(
				"debug",
				"warn: [DebugState] Session reactor is not accepting commands; \
				 add breakpoints skipped"
			);

			return;
		}

		let _ = Applied.await;
	}

	/// Removes breakpoints by id and awaits the reply sent after the snapshot
	/// is published.
	pub async fn RemoveBreakpoints(&self, ids: Vec<String>) {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor
			.send(SessionCommand::RemoveBreakpoints { ids, reply: Reply })
			.await
			.is_err()
		{
			dev_log!(
				"debug",
				"warn: [DebugState] Session reactor is not accepting commands; \
				 remove breakpoints skipped"
			);

			return;
		}

		let _ = Applied.await;
	}

	/// Replaces the focused session id and awaits the reply sent after the
	/// snapshot is published.
	pub async fn SetActiveSession(&self, session_id: Option<String>) {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor
			.send(SessionCommand::SetActiveSession { session_id, reply: Reply })
			.await
			.is_err()
		{
			dev_log!(
				"debug",
				"warn: [DebugState] Session reactor is not accepting commands; \
				 set active session skipped"
			);

			return;
		}

		let _ = Applied.await;
	}

	/// Clears the focused session when it matches `session_id` and awaits the
	/// remaining focused session id.
	pub async fn ClearActiveSession(&self, session_id: &str) -> Option<String> {
		let Actor = self.Actor().await;

		let (Reply, Answer) = oneshot::channel();

		if Actor
			.send(SessionCommand::ClearActiveSession {
				session_id: session_id.to_string(),

				reply: Reply,
			})
			.await
			.is_err()
		{
			dev_log!(
				"debug",
				"warn: [DebugState] Session reactor is not accepting commands; \
				 clear active session skipped"
			);

			return self.Snapshot().ActiveDebugSessionID.clone();
		}

		Answer.await.ok().flatten()
	}

	/// Replaces the focused stack item and awaits the reply sent after the
	/// snapshot is published.
	pub async fn SetActiveStackItem(&self, item: Option<Value>) {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor
			.send(SessionCommand::SetActiveStackItem { item, reply: Reply })
			.await
			.is_err()
		{
			dev_log!(
				"debug",
				"warn: [DebugState] Session reactor is not accepting commands; \
				 set active stack item skipped"
			);

			return;
		}

		let _ = Applied.await;
	}

	/// Appends one console line to `session_id`'s buffer and awaits the
	/// updated `{ sessionId, lines }` snapshot.
	pub async fn AppendConsole(
		&self,

		session_id: &str,

		category: &str,

		output: &str,
	) -> Value {
		let Actor = self.Actor().await;

		let (Reply, Answer) = oneshot::channel();

		if Actor
			.send(SessionCommand::AppendConsole {
				session_id: session_id.to_string(),

				category: category.to_string(),

				output: output.to_string(),

				reply: Reply,
			})
			.await
			.is_err()
		{
			dev_log!(
				"debug",
				"warn: [DebugState] Session reactor is not accepting commands; \
				 append console skipped"
			);

			return self
				.Snapshot()
				.DebugConsoles
				.get(session_id)
				.cloned()
				.unwrap_or_else(|| {
					json!({
						"lines": [],
						"sessionId": session_id,
					})
				});
		}

		Answer.await.unwrap_or_else(|_| {
			self.Snapshot()
				.DebugConsoles
				.get(session_id)
				.cloned()
				.unwrap_or_else(|| {
					json!({
						"lines": [],
						"sessionId": session_id,
					})
				})
		})
	}

	/// Returns the actor handle, starting the actor on first use.
	async fn Actor(&self) -> &ReactorHandle<SessionCommand> {
		self.Actor
			.get_or_init(|| {
				async {
					// The actor's initial state is this handle's snapshot at
					// start time. The task is detached: it ends when every
					// `ReactorHandle` clone is dropped and the mailbox closes.
					let Initial = self.Snapshot();

					let (Actor, _Task) = spawn(
						SessionReactor::new(Initial, self.Snapshot.clone()),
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
use serde_json::{Value, json};
use bbtree::unsync::BBTreeMap;
use tokio::sync::{OnceCell, oneshot};

use super::{
	SessionCommand::SessionCommand,
	SessionReactor::SessionReactor,
	SessionSnapshot::SessionSnapshot,
};
use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::{
		BreakpointEntry::DebugBreakpointEntryRowType as BreakpointEntry,
		DebugSessionEntry::DebugDebugSessionEntry as DebugSessionEntry,
	},
	dev_log,
};
