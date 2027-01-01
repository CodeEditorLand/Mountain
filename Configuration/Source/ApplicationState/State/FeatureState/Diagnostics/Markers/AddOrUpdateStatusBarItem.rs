//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::AddOrUpdateStatusBarItem: AddOrUpdateStatusBarItem

#[cfg(not(feature = "ReactorDiagnostics"))]
impl MarkerState {
	/// Adds or updates a status bar item.
	pub fn AddOrUpdateStatusBarItem(&self, id: String, item: StatusBarDTORow) {
		let _ = self.ActiveStatusBarItems.insert(id, item);

		dev_log!("extensions", "[MarkerState] Status bar item added/updated");
	}
}

#[cfg(feature = "ReactorDiagnostics")]
impl MarkerState {
	/// Adds or updates a status bar item.
	///
	/// # Reactor mode
	///
	/// Under `ReactorDiagnostics` this is an `async fn`: it awaits the typed
	/// `AddOrUpdateStatusBarItem` command's reply after the new snapshot is
	/// published.
	pub async fn AddOrUpdateStatusBarItem(
		&self,

		id: String,

		item: StatusBarDTORow,
	) {
		self.Handle.AddOrUpdateStatusBarItem(id, item).await;

		dev_log!("extensions", "[MarkerState] Status bar item added/updated");
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicU32, Ordering as AtomicOrdering},
};

use Common::StatusBar::DTO::StatusBarDTORow;

use crate::{
	ApplicationState::{
		DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
		State::FeatureState::Diagnostics::Markers::DiagnosticsMarkers as MarkerState,
	},
	dev_log,
};
