//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::GetProvidersForLanguage: GetProvidersForLanguage

impl ExtensionStateProviderRegistrationRow {

	/// Gets all providers for a specific language.
	///
	/// Language-only convenience query: delegates to
	/// `GetProvidersForDocument("", language)`, whose empty document URI skips
	/// the selector's `scheme` and `pattern` constraints.
	pub fn GetProvidersForLanguage(
		&self,

		language:&str,
	) -> Vec<ProviderRegistrationDTO> {
		self.GetProvidersForDocument("", language)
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
