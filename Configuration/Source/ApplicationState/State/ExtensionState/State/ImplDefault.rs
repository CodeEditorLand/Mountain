//! # LibraryMountain::ApplicationState::State::ExtensionState::State::ImplDefault: ImplDefault

impl Default for ExtensionStateStateRow {

	fn default() -> Self {
		dev_log!(
			"extensions",

			"[ExtensionState::State] Initializing default extension state..."
		);

		Self {
			ProviderRegistration:ProviderRegistration::ExtensionStateProviderRegistrationRow::default(),

			Registry:ExtensionRegistry::ExtensionStateExtensionRegistryRow::default(),

			ScanReady:Arc::new(Notify::new()),

			ScannedExtensions:ScannedExtensions::ExtensionStateScannedExtensionsRow::default(),
		}
	}
}

use std::sync::Arc;

use tokio::sync::Notify;

use crate::{
	ApplicationState::State::ExtensionState::{
		ExtensionRegistry,
		ProviderRegistration,
		ScannedExtensions,
		State::ExtensionStateStateRow,
	},
	dev_log,
};
