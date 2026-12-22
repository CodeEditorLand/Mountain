//! # LibraryMountain::ApplicationState::State::ExtensionState::State: composite extension state
//!
//! ## Contract
//!
//! - `State`: combines `Registry`, `ProviderRegistration`, `ScannedExtensions`
//!   and `ScanReady`.
//! - `ScanReady` `MUST` fire once the initial scan writes at least one
//!   extension so boot callers can await it instead of polling.
//! - `GetNextProviderHandle() -> u32`: delegates to `Registry`.
//!
//! ## Limits
//!
//! - In-memory only; does not persist or re-scan extensions.

use std::sync::Arc;

use tokio::sync::Notify;

use super::{ExtensionRegistry, ProviderRegistration, ScannedExtensions};

use crate::dev_log;

/// Extension state combining all extension-related components.
pub struct State {

	/// Extension registry containing command registry and provider state.
	pub Registry:ExtensionRegistry::Registry,

	/// Language provider registration state.
	pub ProviderRegistration:ProviderRegistration::Registration,

	/// Scanned extensions containing discovered extensions.
	pub ScannedExtensions:ScannedExtensions::ScannedExtensionCollection,

	/// Fires once when the initial extension scan has written at least one
	/// extension into `ScannedExtensions`. Callers that need extensions
	/// on the first request (e.g. `extensions:getInstalled` during boot)
	/// can `await` this instead of polling.
	pub ScanReady:Arc<Notify>,
}

impl Default for State {

	fn default() -> Self {
		dev_log!(
			"extensions",

			"[ExtensionState::State] Initializing default extension state..."
		);

		Self {
			ProviderRegistration:ProviderRegistration::Registration::default(),

			Registry:ExtensionRegistry::Registry::default(),

			ScanReady:Arc::new(Notify::new()),

			ScannedExtensions:
				ScannedExtensions::ScannedExtensionCollection::default(),
		}
	}
}

impl State {

	/// Gets the next available unique identifier for a provider registration.
	pub fn GetNextProviderHandle(&self) -> u32 {
		self.Registry.GetNextProviderHandle()
	}
}
