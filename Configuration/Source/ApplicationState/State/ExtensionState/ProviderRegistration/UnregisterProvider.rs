//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::UnregisterProvider: UnregisterProvider

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO;
use crate::dev_log;
use crate::ApplicationState::State::ExtensionState::ProviderRegistration::Struct;

impl Struct {
	/// Unregisters a language provider.
	pub fn UnregisterProvider(&self, handle:u32) {
		self.LanguageProviders.remove(&u64::from(handle));

		dev_log!(
			"extensions",
			"[ProviderRegistration] Provider unregistered with handle: {}",
			handle
		);
	}
}
