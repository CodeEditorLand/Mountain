//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::ImplDefault: ImplDefault

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering as AtomicOrdering;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Diagnostics::Markers::Struct as MarkerState;

impl Default for MarkerState {
	fn default() -> Self {
		dev_log!(
			"extensions",
			"[MarkerState] Initializing default marker state..."
		);

		Self {
			ActiveCustomDocuments:Arc::new(BBTreeMap::new()),

			ActiveSourceControlManagementProvider:Arc::new(AtomicU32::new(0)),

			ActiveStatusBarItems:Arc::new(BBTreeMap::new()),

			NextSourceControlManagementProviderHandle:Arc::new(AtomicU32::new(
				1,
			)),

			SourceControlManagementGroups:Arc::new(BBTreeMap::new()),

			SourceControlManagementProviders:Arc::new(BBTreeMap::new()),

			SourceControlManagementResources:Arc::new(BBTreeMap::new()),
		}
	}
}
