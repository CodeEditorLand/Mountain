//! # Mountain::ApplicationState::State::ExtensionState::ProviderRegistration::ProviderRegistration
//!
//! ## What this is
//!
//! Language provider registration state: a `BBTreeMap` of
//! `ProviderRegistrationDTO` keyed by handle with `GetProviders`,
//! `GetProvider`, `RegisterProvider` (logs on `provider-register`),
//! `UnregisterProvider` and `GetProvidersForLanguage` (selector match).
//!
//! ## What it refuses
//!
//! - Nothing at this level: a missing handle yields `None`.

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO,
	dev_log,
};

/// Language provider registration state.
#[derive(Clone)]
pub struct Registration {
	/// Registered language providers by handle.
	pub LanguageProviders:Arc<BBTreeMap<u32, ProviderRegistrationDTO>>,
}

impl Default for Registration {
	fn default() -> Self {
		dev_log!(
			"extensions",
			"[ProviderRegistration] Initializing default provider \
			 registration..."
		);

		Self { LanguageProviders:Arc::new(BBTreeMap::new()) }
	}
}

impl Registration {
	/// Gets all registered language providers.
	pub fn GetProviders(&self) -> HashMap<u32, ProviderRegistrationDTO> {
		self.LanguageProviders.range_cloned::<u32, _>(..).collect()
	}

	/// Gets a provider by its handle.
	pub fn GetProvider(&self, handle:u32) -> Option<ProviderRegistrationDTO> {
		self.LanguageProviders.read(&handle, |_, Provider| Provider.clone())
	}

	/// Registers a language provider.
	pub fn RegisterProvider(
		&self,

		handle:u32,

		provider:ProviderRegistrationDTO,
	) {
		let _ = self.LanguageProviders.insert(handle, provider);

		// Duplicate of the `provider-register` log line emitted by
		// `MountainVinegRPCService`'s OR match - both fire per
		// provider registration. Route this one to
		// `provider-register` too (now short-muted) so the
		// `extensions` tag stays signal-only (scan start/end,
		// classification changes, install events).
		dev_log!(
			"provider-register",
			"[ProviderRegistration] Provider registered with handle: {}",
			handle
		);
	}

	/// Unregisters a language provider.
	pub fn UnregisterProvider(&self, handle:u32) {
		self.LanguageProviders.remove(&handle);

		dev_log!(
			"extensions",
			"[ProviderRegistration] Provider unregistered with handle: {}",
			handle
		);
	}

	/// Gets all providers for a specific language.
	pub fn GetProvidersForLanguage(
		&self,

		language:&str,
	) -> Vec<ProviderRegistrationDTO> {
		let mut Providers = Vec::new();

		let _ = self.LanguageProviders.scan::<u32, ()>(.., |_, Provider| {
			if Provider.MatchesSelector("", language) {
				Providers.push(Provider.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		Providers
	}
}
