//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::ImplDefault: ImplDefault

impl Default for Struct {
	fn default() -> Self {
		dev_log!(
			"extensions",
			"[ProviderRegistration] Initializing default provider \
			 registration..."
		);

		Self { LanguageProviders:Arc::new(BBTreeMap::new()) }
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
