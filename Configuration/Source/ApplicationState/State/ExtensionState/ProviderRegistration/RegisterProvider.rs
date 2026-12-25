//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::RegisterProvider: RegisterProvider

impl Struct {
	/// Registers a language provider.
	pub fn RegisterProvider(
		&self,

		handle:u32,

		provider:ProviderRegistrationDTO,
	) {
		let _ = self.LanguageProviders.insert(u64::from(handle), provider);

		// Log under `provider-register` rather than `extensions` so the
		// `extensions` tag stays signal-only.
		dev_log!(
			"provider-register",
			"[ProviderRegistration] Provider registered with handle: {}",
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
