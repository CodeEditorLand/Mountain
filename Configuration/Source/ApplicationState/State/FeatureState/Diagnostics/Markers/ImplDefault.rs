//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::ImplDefault: ImplDefault

#[cfg(not(feature = "ReactorDiagnostics"))]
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

/// `ReactorDiagnostics` mode: the handle starts with an empty snapshot (next
/// SCM provider handle 1, active provider 0) and spawns nothing, so
/// `default()` stays valid outside a Tokio runtime; the actor starts lazily
/// on the first async write.
#[cfg(feature = "ReactorDiagnostics")]
impl Default for MarkerState {

	fn default() -> Self {
		dev_log!(
			"extensions",

			"[MarkerState] Initializing default marker state..."
		);

		Self { Handle:super::Reactor::Handle::Handle::new() }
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

use crate::{
	ApplicationState::{
		DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
		State::FeatureState::Diagnostics::Markers::Struct as MarkerState,
	},
	dev_log,
};
