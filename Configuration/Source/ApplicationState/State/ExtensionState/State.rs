//! # Mountain::ApplicationState::State::ExtensionState::State
//!
//! ## What this is
//!
//! Composite extension state struct combining `Registry`
//! (`ExtensionRegistry`), `ProviderRegistration`, `ScannedExtensions` and
//! `ScanReady` (a `Notify` fired once the initial scan writes at least one
//! extension), plus `GetNextProviderHandle`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is an in-memory state struct.

use std::sync::Arc;

use tokio::sync::Notify;

use super::{ExtensionRegistry, ProviderRegistration, ScannedExtensions};
use crate::dev_log;

/// Extension state combining all extension-related components.
pub struct State {
	/// Extension registry containing command registry and provider state.
	pub Registry:ExtensionRegistry::ExtensionRegistry::Registry,

	/// Language provider registration state.
	pub ProviderRegistration:
		ProviderRegistration::ProviderRegistration::Registration,

	/// Scanned extensions containing discovered extensions.
	pub ScannedExtensions:
		ScannedExtensions::ScannedExtensions::ScannedExtensionCollection,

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
			Registry:ExtensionRegistry::ExtensionRegistry::Registry::default(),

			ProviderRegistration:ProviderRegistration::ProviderRegistration::Registration::default(),

			ScannedExtensions:ScannedExtensions::ScannedExtensions::ScannedExtensionCollection::default(),

			ScanReady:Arc::new(Notify::new()),
		}
	}
}

impl State {
	/// Gets the next available unique identifier for a provider registration.
	pub fn GetNextProviderHandle(&self) -> u32 {
		self.Registry.GetNextProviderHandle()
	}
}
