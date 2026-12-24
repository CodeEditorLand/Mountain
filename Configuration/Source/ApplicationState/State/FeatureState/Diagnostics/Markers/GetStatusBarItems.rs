//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::GetStatusBarItems: GetStatusBarItems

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
	/// Gets all active status bar items.
	pub fn GetStatusBarItems(&self) -> HashMap<String, Struct> {
		self.ActiveStatusBarItems.range_cloned::<String, _>(..).collect()
	}
}
