//! # LibraryMountain::IPC::WindAdvancedSync::Operations::ApplyDocumentChange: apply one queued
//! document change
//!
//! ## Contract
//!
//! - `Fn(Sync:&WindAdvancedSync, change:DocumentChange) -> Result<(), String>`:
//!   asks `CheckForConflicts` about `change`, resolves the tracked document's
//!   `file_path`, materialises the new content for `Update`/`Insert`/`Delete`
//!   and writes it through `Common::FileSystem::Writer::ContractWriter`,
//!   updates the document's content hash, version, timestamp and sync state,
//!   marks the matching entry in `pending_changes[change.document_id]` as
//!   `applied` when its `change_id` is found, and logs the elapsed time.
//! - `MUST` refuse a change that `CheckForConflicts` rejects (mechanism:
//!   `Result`).
//! - Refuses a conflict with `"Conflict detected: <cause>"` (mechanism:
//!   `Result` via `match` on `CheckForConflicts`).
//! - `Update` replaces the file with `change.content`; `Insert` appends
//!   `change.content` to the existing file; `Delete` writes `change.content` or
//!   truncates to empty when it is absent; `Move`/`Other` are logged as
//!   unsupported.
//! - Refuses a failed disk write with `"ApplyDocumentChange: <error>"`
//!   (mechanism: `map_err` on the writer `Result`).
//!
//! ## Limits
//!
//! - `DocumentChange` carries no range/offset, so `Insert` is append-only and
//!   `Delete` cannot remove a specific slice.
//! - A change without content for `Update`/`Insert` is logged and only marked
//!   applied (no metadata update); an unknown document id is also marked
//!   applied without touching disk.
//! - Does not roll back the file when the metadata update or applied marking
//!   fails after a successful write.
//! - Recovers a poisoned `document_sync` lock by taking the inner guard
//!   (`Locked`).

#[path = "ApplyDocumentChange/ContentHash.rs"]
pub mod ContentHash;

/// Checks `change` for conflicts, applies its content and marks it applied.
///
/// # Errors
/// Returns `"Conflict detected: <cause>"` when `CheckForConflicts` rejects the
/// change, or `"ApplyDocumentChange: <error>"` when the write fails.
#[cfg(not(feature = "ReactorWindSync"))]
pub(crate) async fn Fn(
	Sync: &WindAdvancedSync,

	change: DocumentChange,
) -> Result<(), String> {
	dev_log!("lifecycle", "Applying document change: {}", change.change_id);

	let Clock = Hosted::Time::System_Clock::System_Clock::New();

	let change_start = Clock.Uptime();

	// Check for conflicts before applying changes
	match Sync.CheckForConflicts(&change).await {
		Err(conflict) => {
			dev_log!("lifecycle", "Conflict detected: {}", conflict);

			return Err(format!("Conflict detected: {}", conflict));
		},

		Ok(_) => {},
	}

	// Resolve the tracked document without holding the sync lock across the
	// filesystem awaits below.
	let Document = M!(Locked(Sync.document_sync))
		.synchronized_documents
		.get(&change.document_id)
		.cloned();

	let Reader: std::sync::Arc<dyn Common::FileSystem::Reader::ContractReader> =
		Sync.runtime.Environment.Require();

	let Writer: std::sync::Arc<dyn Common::FileSystem::Writer::ContractWriter> =
		Sync.runtime.Environment.Require();

	let NewContent: Option<String> = match Document.as_ref() {
		None => {
			dev_log!(
				"lifecycle",
				"warn: [WindAdvancedSync] change {} targets unknown document \
				 {}; marking applied without content",
				change.change_id,
				change.document_id
			);

			None
		},

		Some(Tracked) => {
			let Path = PathBuf::from(&Tracked.file_path);

			match change.change_type {
				ChangeType::Update => change.content.clone(),

				ChangeType::Insert => {
					match &change.content {
						Some(Extra) => {
							Some(format!(
								"{}{}",
								(if Tracked.file_path.is_empty() {
									String::new()
								} else {
									match Reader.ReadFile(&Path).await {
										Ok(Bytes) => {
											String::from_utf8_lossy(&Bytes)
												.into_owned()
										},

										Err(Error) => {
											dev_log!(
												"lifecycle",
												"warn: [WindAdvancedSync] insert \
										 could not read {}: {}; treating \
										 as empty",
												Tracked.file_path,
												Error
											);

											String::new()
										},
									}
								}),
								Extra
							))
						},

						None => None,
					}
				},

				ChangeType::Delete => {
					Some(change.content.clone().unwrap_or_default())
				},

				ChangeType::Move | ChangeType::Other => {
					dev_log!(
						"lifecycle",
						"Unsupported change type: {:?}",
						change.change_type
					);

					None
				},
			}
		},
	};

	if let Some(Content) = NewContent.as_ref() {
		if let Some(Tracked) = Document.as_ref() {
			if !Tracked.file_path.is_empty() {
				Writer
					.WriteFile(
						&PathBuf::from(&Tracked.file_path),
						Content.clone().into_bytes(),
						true,
						true,
					)
					.await
					.map_err(|Error| {
						format!(
							"ApplyDocumentChange: write failed for {}: {}",
							Tracked.file_path, Error
						)
					})?;
			}

			let ContentHash = ContentHash::Fn(Content);

			let mut SyncGuard = M!(Locked(Sync.document_sync));

			if let Some(Entry) =
				SyncGuard.synchronized_documents.get_mut(&change.document_id)
			{
				Entry.content_hash = ContentHash;

				Entry.version = Entry.version.saturating_add(1);

				Entry.last_modified = Hosted::Time::Now_Seconds::Fn();

				Entry.sync_state = SyncState::Synced;
			}
		}
	}

	// Mark change as applied
	let mut sync = M!(Locked(Sync.document_sync));

	match sync.pending_changes.get_mut(&change.document_id) {
		Some(changes) => {
			match changes.iter().position(|c| c.change_id == change.change_id) {
				Some(change_idx) => {
					changes[change_idx].applied = true;
				},

				None => {},
			}
		},

		None => {},
	}

	// Time the change for the log line below.

	dev_log!(
		"ipc",
		"[WindAdvancedSync] Change applied successfully in {:.2}ms: {}",
		Clock.Uptime().saturating_sub(change_start).as_millis(),
		change.change_id
	);

	Ok(())
}

/// Reactor mode: resolves the tracked document from the latest immutable
/// snapshot, performs the filesystem awaits outside the actor, then sends one
/// typed `RecordAppliedChange` command that updates the document metadata and
/// marks the change applied against actor-owned state.
///
/// # Errors
/// Returns `"Conflict detected: <cause>"` when `CheckForConflicts` rejects the
/// change, or `"ApplyDocumentChange: <error>"` when the write fails.
#[cfg(feature = "ReactorWindSync")]
pub(crate) async fn Fn(
	Sync: &WindAdvancedSync,

	change: DocumentChange,
) -> Result<(), String> {
	dev_log!("lifecycle", "Applying document change: {}", change.change_id);

	let Clock = Hosted::Time::System_Clock::System_Clock::New();

	let change_start = Clock.Uptime();

	// Check for conflicts before applying changes
	match Sync.CheckForConflicts(&change).await {
		Err(conflict) => {
			dev_log!("lifecycle", "Conflict detected: {}", conflict);

			return Err(format!("Conflict detected: {}", conflict));
		},

		Ok(_) => {},
	}

	// Resolve the tracked document from the latest immutable snapshot without
	// holding any lock across the filesystem awaits below.
	let Document = Sync.document_sync.Read(|State| {
		State.synchronized_documents.get(&change.document_id).cloned()
	});

	let Reader: std::sync::Arc<dyn Common::FileSystem::Reader::ContractReader> =
		Sync.runtime.Environment.Require();

	let Writer: std::sync::Arc<dyn Common::FileSystem::Writer::ContractWriter> =
		Sync.runtime.Environment.Require();

	let NewContent: Option<String> = match Document.as_ref() {
		None => {
			dev_log!(
				"lifecycle",
				"warn: [WindAdvancedSync] change {} targets unknown document \
				 {}; marking applied without content",
				change.change_id,
				change.document_id
			);

			None
		},

		Some(Tracked) => {
			let Path = PathBuf::from(&Tracked.file_path);

			match change.change_type {
				ChangeType::Update => change.content.clone(),

				ChangeType::Insert => {
					match &change.content {
						Some(Extra) => {
							Some(format!(
								"{}{}",
								(if Tracked.file_path.is_empty() {
									String::new()
								} else {
									match Reader.ReadFile(&Path).await {
										Ok(Bytes) => {
											String::from_utf8_lossy(&Bytes)
												.into_owned()
										},

										Err(Error) => {
											dev_log!(
												"lifecycle",
												"warn: [WindAdvancedSync] insert \
										 could not read {}: {}; treating \
										 as empty",
												Tracked.file_path,
												Error
											);

											String::new()
										},
									}
								}),
								Extra
							))
						},

						None => None,
					}
				},

				ChangeType::Delete => {
					Some(change.content.clone().unwrap_or_default())
				},

				ChangeType::Move | ChangeType::Other => {
					dev_log!(
						"lifecycle",
						"Unsupported change type: {:?}",
						change.change_type
					);

					None
				},
			}
		},
	};

	// Materialise content on disk and derive the new hash before touching
	// actor-owned metadata.
	let AppliedContentHash: Option<String> =
		match (NewContent.as_ref(), Document.as_ref()) {
			(Some(Content), Some(Tracked)) => {
				if !Tracked.file_path.is_empty() {
					Writer
						.WriteFile(
							&PathBuf::from(&Tracked.file_path),
							Content.clone().into_bytes(),
							true,
							true,
						)
						.await
						.map_err(|Error| {
							format!(
								"ApplyDocumentChange: write failed for {}: {}",
								Tracked.file_path, Error
							)
						})?;
				}

				Some(ContentHash::Fn(Content))
			},

			_ => None,
		};

	// One typed command updates the tracked document's metadata (when content
	// was materialised for a known document) and marks the change applied.
	Sync.document_sync
		.RecordAppliedChange(
			change.document_id.clone(),
			change.change_id.clone(),
			AppliedContentHash,
		)
		.await;

	dev_log!(
		"ipc",
		"[WindAdvancedSync] Change applied successfully in {:.2}ms: {}",
		Clock.Uptime().saturating_sub(change_start).as_millis(),
		change.change_id
	);

	Ok(())
}

use std::{
	collections::hash_map::DefaultHasher,
	hash::{Hash, Hasher},
	path::PathBuf,
	time::SystemTime,
};

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	FileSystem::{Reader::ContractReader as _, Writer::ContractWriter as _},
};

use crate::{
	IPC::WindAdvancedSync::{
		Document::{
			ChangeType::DocumentChangeType as ChangeType,
			DocumentChange::DocumentDocumentChange as DocumentChange,
			SyncState::DocumentSyncState as SyncState,
		},
		UI::WindAdvancedSync::UIWindAdvancedSync as WindAdvancedSync,
	},
	dev_log,
};
