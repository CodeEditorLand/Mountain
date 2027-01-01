//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::ImplDefault: ImplDefault

#[cfg(not(feature = "ReactorExtensionState"))]
impl Default for ExtensionStateProviderRegistrationRow {

	fn default() -> Self {
		dev_log!(
			"extensions",

			"[ProviderRegistration] Initializing default provider \
			 registration..."
		);

		Self {
			LanguageProviders:Arc::new(BBTreeMap::new()),

			Registrations:Common::Generated::ProviderRegistration::Provider_Registration::New(),
		}
	}
}

/// `ReactorExtensionState` mode: the handle starts with an empty snapshot and
/// spawns nothing, so `default()` stays valid outside a Tokio runtime; the
/// actor starts lazily on the first async write.
#[cfg(feature = "ReactorExtensionState")]
impl Default for ExtensionStateProviderRegistrationRow {

	fn default() -> Self {
		dev_log!(
			"extensions",

			"[ProviderRegistration] Initializing default provider \
			 registration..."
		);

		Self {
			LanguageProviders:super::Reactor::Handle::Handle::new(),

			Registrations:Common::Generated::ProviderRegistration::Provider_Registration::New(),
		}
	}
}

use std::sync::Arc;


use crate::{
	ApplicationState::{
		DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
		State::ExtensionState::ProviderRegistration::ExtensionStateProviderRegistrationRow,
	},
	dev_log,
};

use bbtree::BBTreeMap;
