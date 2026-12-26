//! # LibraryMountain::ApplicationState::State::ExtensionState::State::ImplDefault: ImplDefault

impl Default for Struct {

	fn default() -> Self {
		dev_log!(
			"extensions",

			"[ExtensionState::State] Initializing default extension state..."
		);

		Self {
			ProviderRegistration:ProviderRegistration::Struct::default(),

			Registry:ExtensionRegistry::Struct::default(),

			ScanReady:Arc::new(Notify::new()),

			ScannedExtensions:ScannedExtensions::Struct::default(),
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
		State::Struct,
	},
	dev_log,
};
