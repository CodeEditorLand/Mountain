//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::RemoveStatusBarItem: RemoveStatusBarItem

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering as AtomicOrdering;
use bbtree::BBTreeMap;
use Common::SourceControlManagement::DTO::Group;
use Common::SourceControlManagement::DTO::Provider;
use Common::SourceControlManagement::DTO::Resource;
use Common::StatusBar::DTO::Struct;
use crate::ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Diagnostics::Markers::Struct;

impl Struct {
	/// Removes a status bar item by its ID.
	pub fn RemoveStatusBarItem(&self, id:&str) {
		self.ActiveStatusBarItems.remove(id);

		dev_log!("extensions", "[MarkerState] Status bar item removed: {}", id);
	}
}
