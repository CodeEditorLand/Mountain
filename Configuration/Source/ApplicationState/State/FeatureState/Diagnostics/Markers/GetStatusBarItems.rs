//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::GetStatusBarItems: GetStatusBarItems

#[cfg(not(feature = "ReactorDiagnostics"))]
impl MarkerState {

	/// Gets all active status bar items.
	pub fn GetStatusBarItems(&self) -> HashMap<String, Struct> {
		self.ActiveStatusBarItems.range_cloned::<String, _>(..).collect()
	}
}

#[cfg(feature = "ReactorDiagnostics")]
impl MarkerState {

	/// Gets all active status bar items.
	pub fn GetStatusBarItems(&self) -> HashMap<String, Struct> {
		self.Handle.Read(|Snapshot| {
			Snapshot
				.ActiveStatusBarItems
				.iter()
				.map(|(ID, Item)| (ID.clone(), (**Item).clone()))
				.collect()
		})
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
