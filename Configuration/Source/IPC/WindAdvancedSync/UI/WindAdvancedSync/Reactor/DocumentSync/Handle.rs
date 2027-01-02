//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::DocumentSync::Handle: Handle

/// Bounded capacity of the document-sync reactor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the document-sync reactor.
///
/// Clones share the latest-value snapshot and the lazily started actor handle.
/// The aggregate itself is never behind a blocking mutex: the actor owns it
/// once started and readers borrow the latest immutable
/// `Arc<DocumentSynchronization>`.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the document-sync aggregate.
	Snapshot: Latest<Arc<DocumentSynchronization>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first commands initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,
}

impl Handle {
	/// Creates a handle whose snapshot is the empty document-sync aggregate:
	/// no documents, no pending changes, zeroed status and `last_sync_time`.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `WindAdvancedSync::new`). The actor starts lazily on
	/// the first command.
	pub fn new() -> Self {
		Self::WithState(DocumentSynchronization {
			last_sync_time: 0,

			pending_changes: BBTreeMap::new(),

			sync_status: SyncStatus {
				conflicted_documents: 0,

				last_sync_duration_ms: 0,

				offline_documents: 0,

				synced_documents: 0,

				total_documents: 0,
			},

			synchronized_documents: BBTreeMap::new(),
		})
	}

	/// Creates a handle whose snapshot is `Initial`.
	///
	/// Does not spawn a task; the actor starts lazily on the first command.
	pub(crate) fn WithState(Initial: DocumentSynchronization) -> Self {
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

		Access: impl FnOnce(&DocumentSynchronization) -> R,
	) -> R {
		let Snapshot = self.Snapshot.borrow();

		Access({
			let Eliminated: &DocumentSynchronization = &**Snapshot;

			Eliminated
		})
	}

	/// Returns a cheap `Arc` clone of the latest snapshot.
	pub fn Snapshot(&self) -> Arc<DocumentSynchronization> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Returns every pending change, flattened in map-value order.
	pub(crate) fn PendingChanges(&self) -> Vec<DocumentChange> {
		self.Read(|State| {
			State.pending_changes.values().flatten().cloned().collect()
		})
	}

	/// Returns a clone of the aggregate sync status.
	pub(crate) fn SyncStatus(&self) -> SyncStatus {
		self.Read(|State| State.sync_status.clone())
	}

	/// Rejects `change` when its document was modified within 10 seconds or is
	/// conflicted; mirrors the default-mode check against the latest snapshot.
	///
	/// # Errors
	/// Returns the recent-modification or conflicted-state message naming the
	/// document.
	pub(crate) fn CheckForConflicts(
		&self,

		change: &DocumentChange,
	) -> Result<(), String> {
		self.Read(|State| {
			match State.synchronized_documents.get(&change.document_id) {
				Some(document) => {
					let current_time = Hosted::Time::Now_Seconds::Fn();

					// If document was modified recently (within last 10
					// seconds), potential conflict.
					if current_time - document.last_modified < 10 {
						return Err(format!(
							"Document {} was modified recently ({}s ago)",
							document.document_id,
							current_time - document.last_modified
						));
					}

					// Check sync state for conflicts.
					if matches!(document.sync_state, SyncState::Conflicted) {
						return Err(format!(
							"Document {} is in conflicted state",
							document.document_id
						));
					}

					Ok(())
				},

				None => Ok(()),
			}
		})
	}

	/// Inserts or replaces a tracked document through the owning actor.
	pub(crate) async fn AddDocument(
		&self,

		document_id: String,

		file_path: String,
	) {
		let _ = self
			.Request::<()>(|reply| {
				Command::AddDocument { document_id, file_path, reply }
			})
			.await;
	}

	/// Records an applied change through the owning actor.
	pub(crate) async fn RecordAppliedChange(
		&self,

		document_id: String,

		change_id: String,

		content_hash: Option<String>,
	) {
		let _ = self
			.Request::<()>(|reply| {
				Command::RecordAppliedChange {
					document_id,

					change_id,

					content_hash,

					reply,
				}
			})
			.await;
	}

	/// Recomputes the aggregate counters through the owning actor.
	pub(crate) async fn UpdateSyncStatus(&self) {
		let _ = self
			.Request::<()>(|reply| Command::UpdateSyncStatus { reply })
			.await;
	}

	/// Runs one sync-status tick through the owning actor and returns the
	/// serialized status payload with the modified count, or `None` when no
	/// document is `Modified`.
	pub(crate) async fn SyncTick(&self) -> Option<(Value, usize)> {
		self.Request::<Option<(Value, usize)>>(|reply| {
			Command::SyncTick { reply }
		})
		.await
		.unwrap_or(None)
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
				"warn: [WindAdvancedSync] Document sync reactor is not \
				 accepting commands; write skipped"
			);

			return None;
		}

		Applied.await.ok()
	}

	/// Returns the document-sync actor handle, starting the actor on first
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
						DocumentSyncReactor::new(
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
use serde_json::Value;
use tokio::sync::{OnceCell, oneshot};
use bbtree::unsync::BBTreeMap;

use super::{Command::Command, DocumentSyncReactor::DocumentSyncReactor};
use crate::{
	IPC::WindAdvancedSync::Document::{
		DocumentChange::DocumentDocumentChange as DocumentChange,
		DocumentSynchronization::DocumentDocumentSynchronization as DocumentSynchronization,
		SyncState::DocumentSyncState as SyncState,
		SyncStatus::DocumentSyncStatus as SyncStatus,
	},
	dev_log,
};
