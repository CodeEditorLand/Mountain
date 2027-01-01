//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::ImplDefault: ImplDefault

#[cfg(not(feature = "ReactorDiagnostics"))]
impl Default for DiagnosticsDiagnostics {

	fn default() -> Self {
		dev_log!(
			"extensions",

			"[DiagnosticsState] Initializing default diagnostics state..."
		);

		Self {
			DiagnosticsMap:Arc::new(BBTreeMap::new()),

			Registrations:Common::Generated::ProviderRegistration::Provider_Registration::New(),
		}
	}
}

/// `ReactorDiagnostics` mode: the handle starts with an empty snapshot and
/// spawns nothing, so `default()` stays valid outside a Tokio runtime; the
/// actor starts lazily on the first async write.
#[cfg(feature = "ReactorDiagnostics")]
impl Default for DiagnosticsDiagnostics {

	fn default() -> Self {
		dev_log!(
			"extensions",

			"[DiagnosticsState] Initializing default diagnostics state..."
		);

		Self {
			DiagnosticsMap:super::Reactor::Handle::Handle::new(),

			Registrations:Common::Generated::ProviderRegistration::Provider_Registration::New(),
		}
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use Common::Contract::Diagnostic::DTO::MarkerData::DTOMarkerData as MarkerDataDTO;

use crate::{
	ApplicationState::State::FeatureState::Diagnostics::Diagnostics::DiagnosticsDiagnostics,
	dev_log,
};
