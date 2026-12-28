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

			ActiveStatusBarItems:Arc::new(BBTreeMap::new()),
		}
	}
}

/// `ReactorDiagnostics` mode: the handle starts with an empty snapshot and
/// spawns nothing, so `default()` stays valid outside a Tokio runtime; the
/// actor starts lazily on the first async write.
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

use std::sync::Arc;

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
		State::FeatureState::Diagnostics::Markers::Struct as MarkerState,
	},
	dev_log,
};
