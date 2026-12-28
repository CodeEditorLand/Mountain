//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::AddOrUpdateStatusBarItem: AddOrUpdateStatusBarItem

#[cfg(not(feature = "ReactorDiagnostics"))]
impl MarkerState {

	/// Adds or updates a status bar item.
	pub fn AddOrUpdateStatusBarItem(&self, id:String, item:Struct) {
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
	pub async fn AddOrUpdateStatusBarItem(&self, id:String, item:Struct) {
		self.Handle.AddOrUpdateStatusBarItem(id, item).await;

		dev_log!("extensions", "[MarkerState] Status bar item added/updated");
	}
}

use std::{
	collections::HashMap,
	sync::{
		Arc,
		atomic::{AtomicU32, Ordering as AtomicOrdering},
	},
};

use bbtree::BBTreeMap;

use Common::StatusBar::DTO::Struct;

use crate::{
	ApplicationState::{
		DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
		State::FeatureState::Diagnostics::Markers::Struct as MarkerState,
	},
	dev_log,
};
