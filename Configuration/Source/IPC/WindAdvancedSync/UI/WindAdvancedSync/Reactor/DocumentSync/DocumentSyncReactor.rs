//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::DocumentSync::DocumentSyncReactor: DocumentSyncReactor

use std::{
	sync::Arc,
	time::{SystemTime, UNIX_EPOCH},
};

use ::Reactor::{
	Actor::{Outbox, Reactor},
	Latest,
};

use serde_json::Value;

use super::Command::Command;

use crate::{
	IPC::WindAdvancedSync::{
		Document::{
			DocumentSynchronization::Struct as DocumentSynchronization,
			SyncState::Enum as SyncState,
			SynchronizedDocument::Struct as SynchronizedDocument,
		},
		Operations::CalculateSyncStatus,
	},
	dev_log,
};

/// Typed reactor that solely owns the document-sync aggregate.
///
/// The aggregate starts as the snapshot handed over at spawn time. Afterwards
/// this actor is the only writer: every command computes against the
/// actor-owned aggregate, swaps in a new immutable
/// `Arc<DocumentSynchronization>` and publishes it to the shared `Latest`
/// before replying.
pub struct DocumentSyncReactor {

	/// The document-sync aggregate owned by this actor.
	State:Arc<DocumentSynchronization>,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot:Latest<Arc<DocumentSynchronization>>,
}

impl DocumentSyncReactor {

	/// Creates a reactor owning `Initial` and publishing snapshots to
	/// `Snapshot`.
	pub fn new(
		Initial:Arc<DocumentSynchronization>,

		Snapshot:Latest<Arc<DocumentSynchronization>>,
	) -> Self {
		Self { State:Initial, Snapshot }
	}

	/// Replaces the actor-owned aggregate with `Next` and publishes it to the
	/// shared latest-value cell.
	fn Publish(&mut self, Next:DocumentSynchronization) {
		let Published = Arc::new(Next);

		self.State = Arc::clone(&Published);

		self.Snapshot.publish(Published);
	}
}

impl Reactor for DocumentSyncReactor {

	type Command = Command;

	type Event = ();

	fn handle(&mut self, command:Self::Command, _out:&mut Outbox<Self::Event>) {
		match command {
			Command::AddDocument { document_id, file_path, reply } => {
				let mut Next = (*self.State).clone();

				let Document = SynchronizedDocument {
					content_hash:"".to_string(),

					document_id:document_id.clone(),

					file_path,

					last_modified:SystemTime::now()
						.duration_since(UNIX_EPOCH)
						.unwrap_or_default()
						.as_secs(),

					sync_state:SyncState::Synced,

					version:1,
				};

				Next.synchronized_documents.insert(document_id, Document);

				self.Publish(Next);

				let _ = reply.send(());
			},

			Command::RecordAppliedChange {
				document_id,

				change_id,

				content_hash,

				reply,
			} => {
				let mut Next = (*self.State).clone();

				let mut Changed = false;

				if let Some(ContentHash) = content_hash {
					if let Some(Entry) =
						Next.synchronized_documents.get_mut(&document_id)

					{
						Entry.content_hash = ContentHash;

						Entry.version = Entry.version.saturating_add(1);

						Entry.last_modified = SystemTime::now()
							.duration_since(UNIX_EPOCH)
							.unwrap_or_default()
							.as_secs();

						Entry.sync_state = SyncState::Synced;

						Changed = true;
					}
				}

				if let Some(Changes) =
					Next.pending_changes.get_mut(&document_id)

				{
					if let Some(Index) = Changes
						.iter()
						.position(|Change| Change.change_id == change_id)

					{
						Changes[Index].applied = true;

						Changed = true;
					}
				}

				if Changed {
					self.Publish(Next);
				}

				let _ = reply.send(());
			},

			Command::UpdateSyncStatus { reply } => {
				let mut Next = (*self.State).clone();

				Next.sync_status.total_documents =
					Next.synchronized_documents.len() as u32;

				Next.sync_status.synced_documents =
					Next.synchronized_documents
						.values()
						.filter(|Document| {
							matches!(Document.sync_state, SyncState::Synced)
						})
						.count() as u32;

				Next.sync_status.conflicted_documents =
					Next.synchronized_documents
						.values()
						.filter(|Document| {
							matches!(Document.sync_state, SyncState::Conflicted)
						})
						.count() as u32;

				Next.sync_status.offline_documents =
					Next.synchronized_documents
						.values()
						.filter(|Document| {
							matches!(Document.sync_state, SyncState::Offline)
						})
						.count() as u32;

				Next.last_sync_time = SystemTime::now()
					.duration_since(UNIX_EPOCH)
					.unwrap_or_default()
					.as_secs();

				self.Publish(Next);

				let _ = reply.send(());
			},

			Command::SyncTick { reply } => {
				let ModifiedDocuments:Vec<String> = self
					.State
					.synchronized_documents
					.iter()
					.filter(|(_, Document)| {
						Document.sync_state == SyncState::Modified
					})
					.map(|(DocumentID, _)| DocumentID.clone())
					.collect();

				if ModifiedDocuments.is_empty() {
					let _ = reply.send(None);
				} else {
					dev_log!(
						"ipc",

						"Synchronizing {} documents",

						ModifiedDocuments.len()
					);

					let mut Next = (*self.State).clone();

					// The tick stamps milliseconds (unlike the seconds
					// `UpdateSyncStatus` writes) and recomputes the whole
					// status through `CalculateSyncStatus`.
					Next.last_sync_time = SystemTime::now()
						.duration_since(UNIX_EPOCH)
						.unwrap_or_default()
						.as_millis()

						as u64;

					Next.sync_status =
						CalculateSyncStatus::Fn(&Next.synchronized_documents);

					let Payload:Value = serde_json::to_value(&Next.sync_status)
						.unwrap_or(Value::Null);

					self.Publish(Next);

					let _ =
						reply.send(Some((Payload, ModifiedDocuments.len())));
				}
			},
		}
	}
}
