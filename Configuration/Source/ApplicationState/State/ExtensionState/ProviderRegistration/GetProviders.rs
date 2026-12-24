//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::GetProviders: GetProviders

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO;
use crate::dev_log;
use crate::ApplicationState::State::ExtensionState::ProviderRegistration::Struct;

impl Struct {
	/// Gets all registered language providers.
	pub fn GetProviders(&self) -> HashMap<u32, ProviderRegistrationDTO> {
		self.LanguageProviders
			.range_cloned::<u64, _>(..)
			.map(|(Handle, Provider)| (Handle as u32, Provider))
			.collect()
	}
}
