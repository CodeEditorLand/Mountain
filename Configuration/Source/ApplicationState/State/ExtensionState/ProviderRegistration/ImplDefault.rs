//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::ImplDefault: ImplDefault

impl Default for Struct {
	fn default() -> Self {
		dev_log!(
			"extensions",
			"[ProviderRegistration] Initializing default provider \
			 registration..."
		);

		Self { LanguageProviders:Arc::new(BBTreeMap::new()) }
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO;
use crate::dev_log;
use crate::ApplicationState::State::ExtensionState::ProviderRegistration::Struct;
