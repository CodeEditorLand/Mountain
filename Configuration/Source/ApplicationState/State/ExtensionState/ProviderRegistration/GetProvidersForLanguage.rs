//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::GetProvidersForLanguage: GetProvidersForLanguage

impl Struct {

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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
		State::ExtensionState::ProviderRegistration::Struct,
	},
	dev_log,
};
