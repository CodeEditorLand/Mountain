//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::UnregisterProvider: UnregisterProvider

impl ExtensionStateProviderRegistrationRow {

	/// Unregisters a language provider.
	///
	/// Default mode only: synchronous in-place removal; an absent handle is a
	/// no-op.
	#[cfg(not(feature = "ReactorExtensionState"))]
	pub fn UnregisterProvider(&self, handle:u32) -> bool {
		let Removed =
			self.LanguageProviders.remove(&u64::from(handle)).is_some();

		let _ = self
			.Registrations
			.Release_LanguageFeature(&format!("handle:{}", handle));

		dev_log!(
			"extensions",

			"[ProviderRegistration] Provider unregistered with handle: {}",

			handle
		);

		Removed
	}

	/// Unregisters a language provider through the owning reactor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorExtensionState` this is an `async fn`: it sends the typed
	/// `UnregisterProvider` command to the provider registration reactor and
	/// awaits the reply sent after the new immutable snapshot is published.
	/// Returns whether a provider existed under `handle`; removing an absent
	/// handle is still a no-op. The default mode signature is the synchronous
	/// removal returning `()`.
	#[cfg(feature = "ReactorExtensionState")]
	pub async fn UnregisterProvider(&self, handle:u32) -> bool {
		let _ = self
			.Registrations
			.Release_LanguageFeature(&format!("handle:{}", handle));

		dev_log!(
			"extensions",

			"[ProviderRegistration] Provider unregistered with handle: {}",

			handle
		);

		self.LanguageProviders.UnregisterProvider(handle).await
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
