//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::GetProvider: GetProvider

impl Struct {

	/// Gets a provider by its handle.
	pub fn GetProvider(&self, handle:u32) -> Option<ProviderRegistrationDTO> {
		self.LanguageProviders
			.read(&u64::from(handle), |_, Provider| Provider.clone())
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
