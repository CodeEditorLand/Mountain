//! # LibraryMountain::Environment::LanguageFeatureProvider::Registration: provider registration and unregistration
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

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use serde_json::Value;

use crate::{
	ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO,
	Environment::LanguageFeatureProvider::Lifecycle,
	dev_log,
};

/// Registers a provider and returns its minted handle.
pub(super) async fn RegisterProvider(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	side_car_identifier:String,

	provider_type:ProviderType::Enum,

	selector_dto:Value,

	extension_identifier_dto:Value,

	options_dto:Option<Value>,
) -> Result<u32, Error_Common::Enum> {
	let handle = Environment.ApplicationState.GetNextProviderHandle();

	let new_registration = ProviderRegistrationDTO {
		ExtensionIdentifier:extension_identifier_dto,

		Handle:handle,

		Options:options_dto,

		ProviderType:provider_type,

		Selector:selector_dto,

		SideCarIdentifier:side_car_identifier,
	};

	let _ = Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.LanguageProviders
		.insert(u64::from(handle), new_registration);

	if let Some(Kind) = Lifecycle::Kind::FromProvider(provider_type) {
		Lifecycle::ProviderRegistered(handle, Kind);
	}

	Ok(handle)
}

/// Removes the provider registered under `handle`, warning when none exists.
pub(super) async fn UnregisterProvider(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	handle:u32,
) -> Result<(), Error_Common::Enum> {
	if Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.LanguageProviders
		.remove(&u64::from(handle))
		.is_none()
	{
		dev_log!(
			"extensions",
			"warn: Attempted to unregister non-existent provider handle: {}",
			handle
		);
	}

	Lifecycle::ProviderUnregistered(handle);

	Ok(())
}
