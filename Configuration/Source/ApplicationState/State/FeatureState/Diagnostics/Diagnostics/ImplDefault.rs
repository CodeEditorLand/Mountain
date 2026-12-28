//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::ImplDefault: ImplDefault

#[cfg(not(feature = "ReactorDiagnostics"))]
impl Default for Struct {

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
impl Default for Struct {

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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		State::FeatureState::Diagnostics::Diagnostics::Struct,
	},
	dev_log,
};

use Common::Contract::Diagnostic::DTO::MarkerData::Struct as MarkerDataDTO;
