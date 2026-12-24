//! # LibraryMountain::ApplicationState::State::ExtensionState::State::ImplDefault: ImplDefault

use std::sync::Arc;
use tokio::sync::Notify;
use crate::ApplicationState::State::ExtensionState::ExtensionRegistry;
use crate::ApplicationState::State::ExtensionState::ProviderRegistration;
use crate::ApplicationState::State::ExtensionState::ScannedExtensions;
use crate::dev_log;
use crate::ApplicationState::State::ExtensionState::State::Struct;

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

			ScannedExtensions:
				ScannedExtensions::Struct::default(),
		}
	}
}
