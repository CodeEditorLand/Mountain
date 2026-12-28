//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::GetProviders: GetProviders

impl Struct {

	/// Gets all registered language providers.
	pub fn GetProviders(&self) -> HashMap<u32, ProviderRegistrationDTO> {
		self.LanguageProviders
			.range_cloned::<u64, _>(..)
			.map(|(Handle, Provider)| (Handle as u32, Provider))
			.collect()
	}
}

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
		State::ExtensionState::ProviderRegistration::Struct,
	},
	dev_log,
};
