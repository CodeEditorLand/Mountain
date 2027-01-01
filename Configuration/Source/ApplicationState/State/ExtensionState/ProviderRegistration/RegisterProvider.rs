//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::RegisterProvider: RegisterProvider

impl ExtensionStateProviderRegistrationRow {

	/// Registers a language provider.
	///
	/// Default mode only: synchronous in-place insert under the handle.
	#[cfg(not(feature = "ReactorExtensionState"))]
	pub fn RegisterProvider(
		&self,

		handle:u32,

		provider:ProviderRegistrationDTO,
	) -> bool {
		if let Err(Refusal) = self.Registrations.Replace_LanguageFeature(
			&format!("handle:{}", handle),

			&provider.SideCarIdentifier,
		) {
			dev_log!(
				"provider-register",

				"[ProviderRegistration] Provider registration refused: {}",

				Refusal.Message
			);

			return false;
		}

		let _ = self.LanguageProviders.insert(u64::from(handle), provider);

		// Log under `provider-register` rather than `extensions` so the
		// `extensions` tag stays signal-only.
		dev_log!(
			"provider-register",

			"[ProviderRegistration] Provider registered with handle: {}",

			handle
		);

		true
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
	) -> bool {
		if let Err(Refusal) = self.Registrations.Replace_LanguageFeature(
			&format!("handle:{}", handle),

			&provider.SideCarIdentifier,
		) {
			dev_log!(
				"provider-register",

				"[ProviderRegistration] Provider registration refused: {}",

				Refusal.Message
			);

			return false;
		}

		self.LanguageProviders.RegisterProvider(handle, provider).await;

		// Log under `provider-register` rather than `extensions` so the
		// `extensions` tag stays signal-only.
		dev_log!(
			"provider-register",

			"[ProviderRegistration] Provider registered with handle: {}",

			handle
		);

		true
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
