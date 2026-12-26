//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::GetProvidersForLanguage: GetProvidersForLanguage

impl Struct {

	/// Gets all providers for a specific language.
	pub fn GetProvidersForLanguage(
		&self,

		language:&str,
	) -> Vec<ProviderRegistrationDTO> {
		let mut Providers = Vec::new();

		let _ = self.LanguageProviders.scan::<u64, ()>(.., |_, Provider| {
			if Provider.MatchesSelector("", language) {
				Providers.push(Provider.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		Providers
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
