//! # LibraryMountain::ApplicationState::State::ExtensionState::State: composite extension state
//!
//! ## Contract
//!
//! - `ExtensionStateStateRow`: combines `Registry`, `ProviderRegistration`,
//!   `ScannedExtensions` and `ScanReady`.
//! - `ScanReady` `MUST` fire once the initial scan writes at least one
//!   extension so boot callers can await it instead of polling.
//! - `GetNextProviderHandle() -> u32`: delegates to `Registry`.
//!
//! - Without `ReactorExtensionState`: `ProviderRegistration` and
//!   `ScannedExtensions` are the shared `Arc<BBTreeMap<...>>` tables mutated
//!   in place.
//! - With `ReactorExtensionState`: `ProviderRegistration` and
//!   `ScannedExtensions` each compose a per-aggregate reactor handle
//!   (`ProviderRegistration::Reactor` / `ScannedExtensions::Reactor`). Their
//!   `Default` impls spawn nothing and lazily start their actor on the first
//!   write, so `State::ExtensionStateStateRow::default()` stays valid outside a
//!   Tokio runtime.
//! - `ScanReady` and the scan-generation behaviour around it are unchanged in
//!   both modes: the scanner still notifies `ScanReady` after installing the
//!   scanned map and bumping the generation.
//!
//! ## Limits
//!
//! - In-memory only; does not persist or re-scan extensions.

/// Extension state combining all extension-related components.
pub struct ExtensionStateStateRow {
	/// Extension registry containing command registry and provider state.
	pub Registry: ExtensionRegistry::ExtensionStateExtensionRegistryRow,

	/// Language provider registration state.
	pub ProviderRegistration:
		ProviderRegistration::ExtensionStateProviderRegistrationRow,

	/// Scanned extensions containing discovered extensions.
	pub ScannedExtensions:
		ScannedExtensions::ExtensionStateScannedExtensionsRow,

	/// Fires once when the initial extension scan has written at least one
	/// extension into `ScannedExtensions`. Callers that need extensions
	/// on the first request (e.g. `extensions:getInstalled` during boot)
	/// can `await` this instead of polling.
	pub ScanReady: Arc<Notify>,
}

pub mod ImplDefault;

pub mod GetNextProviderHandle;

use std::sync::Arc;

use tokio::sync::Notify;

use crate::{
	ApplicationState::State::ExtensionState::{
		ExtensionRegistry,
		ProviderRegistration,
		ScannedExtensions,
	},
	dev_log,
};
