//! # LibraryMountain::ProcessManagement::InitializationData::Configuration: configuration init payloads
//!
//! ## Contract
//!
//! - Declares the configuration init payload helpers:
//!   `BuildConfigurationInitData`, `ConstructConfigurationInitializationData`
//!   and `SendCocoonConfigurationChanged`. The vanilla `ConfigurationModel`
//!   projection (`ModelOf`) and the override-key parser (`OverrideIdentifiers`)
//!   live in the one configuration runtime
//!   (`Environment::Workspace::ConfigurationProvider::Runtime`). Settings
//!   layers are read through the one configuration loading owner
//!   (`ConfigurationProvider::Loading::ReadAndParseConfigurationFile`), which
//!   owns the `SettingsFileCache` parse cache; no init-data reader parses
//!   settings files directly.
//! - `MUST` keep each helper at its declared module path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one helper.

/// Builds the vanilla `IConfigurationInitData` payload.
pub mod BuildConfigurationInitData;

/// Builds the hosted extension-host configuration payload.
pub mod ConstructConfigurationInitializationData;

/// Sends `configuration.changed` to Cocoon.
pub mod SendCocoonConfigurationChanged;
