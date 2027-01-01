//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::GetProviders: GetProviders

impl ExtensionStateProviderRegistrationRow {

	/// Gets all registered language providers.
	pub fn GetProviders(&self) -> BBTreeMap<u32, ProviderRegistrationDTO> {
		self.LanguageProviders
			.range_cloned::<u64, _>(..)
			.map(|(Handle, Provider)| (Handle as u32, Provider))
			.collect()
	}
}

use std::sync::Arc;

use bbtree::unsync::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
		State::ExtensionState::ProviderRegistration::ExtensionStateProviderRegistrationRow,
	},
	dev_log,
};
