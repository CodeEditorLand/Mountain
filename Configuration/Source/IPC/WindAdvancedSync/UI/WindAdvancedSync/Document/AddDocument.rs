//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Document::AddDocument: add document for synchronization

#[cfg(not(feature = "ReactorWindSync"))]
impl UIWindAdvancedSync {
	/// Add document for synchronization
	pub async fn AddDocument(
		&self,

		document_id: String,

		file_path: String,
	) -> Result<(), String> {
		let mut sync = M!(Locked(self.document_sync));

		let document = SynchronizedDocument {
			content_hash: "".to_string(),

			document_id: document_id.clone(),

			file_path,

			last_modified: Hosted::Time::Now_Seconds::Fn(),

			sync_state: SyncState::Synced,

			version: 1,
		};

		sync.synchronized_documents.insert(document_id, document);

		dev_log!("lifecycle", "Document added for synchronization");

		Ok(())
	}
}

#[cfg(feature = "ReactorWindSync")]
impl UIWindAdvancedSync {
	/// Add document for synchronization.
	///
	/// Reactor mode: sends the typed `AddDocument` command to the
	/// document-sync reactor and awaits the reply sent after the new snapshot
	/// is published.
	pub async fn AddDocument(
		&self,

		document_id: String,

		file_path: String,
	) -> Result<(), String> {
		self.document_sync.AddDocument(document_id, file_path).await;

		dev_log!("lifecycle", "Document added for synchronization");

		Ok(())
	}
}

use super::*;
