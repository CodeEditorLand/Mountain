//! # LibraryMountain::ApplicationState::State::ExtensionState::State: composite extension state
//!
//! ## Contract
//!
//! - `Struct`: combines `Registry`, `ProviderRegistration`, `ScannedExtensions`
//!   and `ScanReady`.
//! - `ScanReady` `MUST` fire once the initial scan writes at least one
//!   extension so boot callers can await it instead of polling.
//! - `GetNextProviderHandle() -> u32`: delegates to `Registry`.
//!
//! ## Limits
//!
//! - In-memory only; does not persist or re-scan extensions.

/// Extension state combining all extension-related components.
pub struct Struct {
	/// Extension registry containing command registry and provider state.
	pub Registry:ExtensionRegistry::Struct,

	/// Language provider registration state.
	pub ProviderRegistration:ProviderRegistration::Struct,

	/// Scanned extensions containing discovered extensions.
	pub ScannedExtensions:ScannedExtensions::Struct,

	/// Fires once when the initial extension scan has written at least one
	/// extension into `ScannedExtensions`. Callers that need extensions
	/// on the first request (e.g. `extensions:getInstalled` during boot)
	/// can `await` this instead of polling.
	pub ScanReady:Arc<Notify>,
}

pub mod ImplDefault;
pub mod GetNextProviderHandle;

use std::sync::Arc;
use tokio::sync::Notify;
use crate::ApplicationState::State::ExtensionState::ExtensionRegistry;
use crate::ApplicationState::State::ExtensionState::ProviderRegistration;
use crate::ApplicationState::State::ExtensionState::ScannedExtensions;
use crate::dev_log;
