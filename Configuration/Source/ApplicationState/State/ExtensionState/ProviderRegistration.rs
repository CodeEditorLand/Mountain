//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration: language provider registry
//!
//! ## Contract
//!
//! - `Registration`: holds language providers in a `BBTreeMap<u64, ...>` keyed
//!   by handle.
//! - `GetProviders() -> HashMap<u32, ProviderRegistrationDTO>`: returns all
//!   providers keyed by their `u32` handle.
//! - `RegisterProvider(<handle>, <provider>)`: inserts or replaces the provider
//!   and logs under the `provider-register` tag.
//! - `GetProvidersForLanguage(<language>) -> Vec<ProviderRegistrationDTO>`:
//!   returns providers whose selector language list contains `<language>`.
//!
//! ## Limits
//!
//! - A missing handle yields `None`; unregistering an absent handle is a no-op.
//! - `GetProvidersForLanguage` ignores the document URI selector argument.

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO,
	dev_log,
};

/// Language provider registration state.
#[derive(Clone)]
pub struct Registration {

	/// Registered language providers by handle (handles are `u32`; the map
	/// key is `u64` because a thread-shared `BBTreeMap` needs a key with an
	/// inline key and only 64- and 128-bit integers have one).
	pub LanguageProviders:Arc<BBTreeMap<u64, ProviderRegistrationDTO>>,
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
		self.LanguageProviders
			.range_cloned::<u64, _>(..)
			.map(|(Handle, Provider)| (Handle as u32, Provider))
			.collect()
	}

	/// Gets a provider by its handle.
	pub fn GetProvider(&self, handle:u32) -> Option<ProviderRegistrationDTO> {
		self.LanguageProviders
			.read(&u64::from(handle), |_, Provider| Provider.clone())
	}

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

	/// Unregisters a language provider.
	pub fn UnregisterProvider(&self, handle:u32) {
		self.LanguageProviders.remove(&u64::from(handle));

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

		let _ = self.LanguageProviders.scan::<u64, ()>(.., |_, Provider| {
			if Provider.MatchesSelector("", language) {
				Providers.push(Provider.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		Providers
	}
}
