//! # LibraryMountain::ProcessManagement::InitializationData::Configuration: configuration init payloads
//!
//! ## Contract
//!
//! - Declares the configuration helpers: `InsertSetting`, `FlattenSettingKeys`,
//!   `OverrideIdentifiers`, `ConfigurationModelOf`, `ReadSettingsFile`,
//!   `BuildConfigurationInitData`, `ConstructConfigurationInitializationData`
//!   and `SendCocoonConfigurationChanged`.
//! - `MUST` keep each helper at its declared module path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one helper.

/// Inserts one dotted settings key into a nested tree.
pub mod InsertSetting;

/// Flattens one settings entry into dotted leaf keys.
pub mod FlattenSettingKeys;

/// Recognizes `[<language>]` override keys.
pub mod OverrideIdentifiers;

/// Builds one vanilla `ConfigurationModel`.
pub mod ConfigurationModelOf;

/// Reads one settings file into a JSON object.
pub mod ReadSettingsFile;

/// Builds the vanilla `IConfigurationInitData` payload.
pub mod BuildConfigurationInitData;

/// Builds the hosted extension-host configuration payload.
pub mod ConstructConfigurationInitializationData;

/// Sends `configuration.changed` to Cocoon.
pub mod SendCocoonConfigurationChanged;
