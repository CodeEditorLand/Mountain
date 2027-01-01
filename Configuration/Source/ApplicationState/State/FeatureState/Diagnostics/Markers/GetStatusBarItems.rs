//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::GetStatusBarItems: GetStatusBarItems

#[cfg(not(feature = "ReactorDiagnostics"))]
impl MarkerState {

	/// Gets all active status bar items.
	pub fn GetStatusBarItems(&self) -> BBTreeMap<String, StatusBarDTORow> {
		self.ActiveStatusBarItems.range_cloned::<String, _>(..).collect()
	}
}

#[cfg(feature = "ReactorDiagnostics")]
impl MarkerState {

	/// Gets all active status bar items.
	pub fn GetStatusBarItems(&self) -> BBTreeMap<String, StatusBarDTORow> {
		self.Handle.Read(|Snapshot| {
			Snapshot
				.ActiveStatusBarItems
				.iter()
				.map(|(ID, Item)| (ID.clone(), (**Item).clone()))
				.collect()
		})
	}
}

use std::sync::{
		Arc,
		atomic::{AtomicU32, Ordering as AtomicOrdering},
	};

use bbtree::unsync::BBTreeMap;

use Common::StatusBar::DTO::StatusBarDTORow;

use crate::{
	ApplicationState::{
		DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
		State::FeatureState::Diagnostics::Markers::DiagnosticsMarkers as MarkerState,
	},
	dev_log,
};
