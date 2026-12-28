//! # LibraryMountain::ProcessManagement::InitializationData::Configuration: configuration init payloads
//!
//! ## Contract
//!
//! - Declares the configuration init payload helpers: `ReadSettingsFile`,
//!   `BuildConfigurationInitData`, `ConstructConfigurationInitializationData`
//!   and `SendCocoonConfigurationChanged`. The vanilla `ConfigurationModel`
//!   projection (`ModelOf`) and the override-key parser (`OverrideIdentifiers`)
//!   live in the one configuration runtime
//!   (`Environment::Workspace::ConfigurationProvider::Runtime`).
//! - `MUST` keep each helper at its declared module path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one helper.

/// Reads one settings file into a JSON object.
pub mod ReadSettingsFile;

/// Builds the vanilla `IConfigurationInitData` payload.
pub mod BuildConfigurationInitData;

/// Builds the hosted extension-host configuration payload.
pub mod ConstructConfigurationInitializationData;

/// Sends `configuration.changed` to Cocoon.
pub mod SendCocoonConfigurationChanged;
