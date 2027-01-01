//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::GetProvider: GetProvider

impl ExtensionStateProviderRegistrationRow {

	/// Gets a provider by its handle.
	pub fn GetProvider(&self, handle:u32) -> Option<ProviderRegistrationDTO> {
		self.LanguageProviders
			.read(&u64::from(handle), |_, Provider| Provider.clone())
	}
}

use std::sync::Arc;


use crate::{
	ApplicationState::{
		DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
		State::ExtensionState::ProviderRegistration::ExtensionStateProviderRegistrationRow,
	},
	dev_log,
};
