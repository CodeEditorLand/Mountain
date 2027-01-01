//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::Reactor::Command: Command

use Common::StatusBar::DTO::StatusBarDTORow as StatusBarDTO;
use tokio::sync::oneshot;

use crate::ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO;

/// Typed commands accepted by the markers reactor.
pub enum Command {
	/// Inserts or replaces a custom document.
	AddOrUpdateCustomDocument {
		/// Custom document ID.
		id: String,

		/// Custom document state to store.
		document: CustomDocumentStateDTO,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes a custom document by ID.
	RemoveCustomDocument {
		/// Custom document ID to remove.
		id: String,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Inserts or replaces a status bar item.
	AddOrUpdateStatusBarItem {
		/// Status bar item ID.
		id: String,

		/// Status bar item to store.
		item: StatusBarDTO,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes a status bar item by ID.
	RemoveStatusBarItem {
		/// Status bar item ID to remove.
		id: String,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},
}
