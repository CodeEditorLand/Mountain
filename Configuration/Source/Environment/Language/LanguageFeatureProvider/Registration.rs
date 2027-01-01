//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Registration: provider registration and unregistration
//!
//! ## Contract
//!
//! - `RegisterProvider(<Environment>, <SideCar>, <ProviderType>, <Selector>,
//!   <Extension>, <Options>) -> Result<u32, Error_Common::Enum>`: mints a
//!   handle via `GetNextProviderHandle`, inserts the `ProviderRegistrationDTO`
//!   under `u64::from(handle)` in `LanguageProviders`, and returns the handle.
//! - `UnregisterProvider(<Environment>, <Handle>) -> Result<(),
//!   Error_Common::Enum>`: removes the registration stored under `<Handle>`.
//! - `MUST` treat an unknown handle as a no-op: logs a warning and returns
//!   `Ok(())` (mechanism: `match` on `remove(...).is_none()`).
//! - `MUST` mirror the registration in the resolve lifecycle:
//!   `RegisterProvider` calls `Lifecycle::ProviderRegistered(handle, kind)` and
//!   `UnregisterProvider` calls `Lifecycle::ProviderUnregistered(handle)` so
//!   `$resolve*`/`$release*` callbacks are validated against live providers.
//!
//! ## Limits
//!
//! - Insertion collisions are not reported: the `insert` result is discarded,
//!   so a colliding handle silently replaces the earlier registration.
//! - No error path is implemented; both functions always return `Ok`.

/// RegisterProvider.
#[path = "Registration/RegisterProvider.rs"]
pub mod RegisterProvider;

/// UnregisterProvider.
#[path = "Registration/UnregisterProvider.rs"]
pub mod UnregisterProvider;

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};

use serde_json::Value;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::LanguageFeatureProvider::Lifecycle,
	dev_log,
};
