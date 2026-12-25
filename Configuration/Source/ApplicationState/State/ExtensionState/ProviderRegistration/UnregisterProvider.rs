//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::UnregisterProvider: UnregisterProvider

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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
		State::ExtensionState::ProviderRegistration::Struct,
	},
	dev_log,
};
