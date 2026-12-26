//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::RegisterProvider: RegisterProvider

impl Struct {

	/// Registers a language provider.
	///
	/// Default mode only: synchronous in-place insert under the handle.
	#[cfg(not(feature = "ReactorExtensionState"))]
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

	/// Registers a language provider through the owning reactor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorExtensionState` this is an `async fn`: it sends the typed
	/// `RegisterProvider` command to the provider registration reactor and
	/// awaits the reply sent after the new immutable snapshot is published.
	/// The default mode signature is the synchronous insert.
	#[cfg(feature = "ReactorExtensionState")]
	pub async fn RegisterProvider(
		&self,

		handle:u32,

		provider:ProviderRegistrationDTO,
	) {
		self.LanguageProviders.RegisterProvider(handle, provider).await;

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
