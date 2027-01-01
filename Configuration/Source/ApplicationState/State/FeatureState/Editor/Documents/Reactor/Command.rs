//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::Reactor::Command: Command

use tokio::sync::oneshot;

use crate::ApplicationState::DTO::Document::DocumentStateDTO::DocumentDocumentStateDTO as DocumentStateDTO;

/// Typed commands accepted by the open-document reactor.
pub enum Command {
	/// Inserts a new document or replaces the document stored at `uri`.
	AddOrUpdate {
		/// Document key in the open-document map.
		uri: String,

		/// Complete document value to store.
		document: DocumentStateDTO,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes the document stored at `uri`, if any.
	Remove {
		/// Document key in the open-document map.
		uri: String,

		/// Sends the removed document, or `None` when `uri` was absent, after
		/// the new snapshot has been published.
		reply: oneshot::Sender<Option<DocumentStateDTO>>,
	},

	/// Removes every open document.
	Clear {
		/// Completes after the empty snapshot has been published.
		reply: oneshot::Sender<()>,
	},
}
