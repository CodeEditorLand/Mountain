//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::Clear: drops every registered language provider
//!
//! ## Contract
//!
//! - `Clear() -> usize`: removes every registered language provider and returns
//!   how many were removed. Default mode only: synchronous in-place removal of
//!   every key.
//! - Under `ReactorExtensionState` `Clear()` is an `async fn`: it sends the
//!   typed `Clear` command to the provider registration reactor and awaits the
//!   reply carrying the removed count, sent after the empty snapshot is
//!   published.
//!
//! ## Limits
//!
//! - The caller owns the lifecycle boundary: Mountain calls it before a fresh
//!   extension host is launched so language providers registered by the dead
//!   host are never returned to the next session.

impl ExtensionStateProviderRegistrationRow {

	/// Removes every registered language provider.
	///
	/// Default mode only: synchronous in-place removal of every handle.
	#[cfg(not(feature = "ReactorExtensionState"))]
	pub fn Clear(&self) -> usize {
		let mut Handles = Vec::new();

		let _ = self.LanguageProviders.scan::<u64, ()>(.., |Handle, _| {
			Handles.push(*Handle);

			std::ops::ControlFlow::Continue(())
		});

		let mut Removed = 0;

		for Handle in Handles {
			if self.LanguageProviders.remove(&Handle).is_some() {
				Removed += 1;
			}
		}

		let _ = self.Registrations.Release_Family(
			Common::Generated::ProviderRegistration::Family::LanguageFeatures,
		);

		dev_log!(
			"extensions",

			"[ProviderRegistration] Cleared {} providers for a fresh \
			 extension-host session",
			Removed
		);

		Removed
	}

	/// Removes every registered language provider through the owning reactor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorExtensionState` this is an `async fn`: it sends the typed
	/// `Clear` command to the provider registration reactor and awaits the
	/// reply carrying the removed count.
	#[cfg(feature = "ReactorExtensionState")]
	pub async fn Clear(&self) -> usize {
		let Removed = self.LanguageProviders.Clear().await;

		let _ = self.Registrations.Release_Family(
			Common::Generated::ProviderRegistration::Family::LanguageFeatures,
		);

		dev_log!(
			"extensions",

			"[ProviderRegistration] Cleared {} providers for a fresh \
			 extension-host session",
			Removed
		);

		Removed
	}
}

use crate::{
	ApplicationState::State::ExtensionState::ProviderRegistration::ExtensionStateProviderRegistrationRow,
	dev_log,
};
