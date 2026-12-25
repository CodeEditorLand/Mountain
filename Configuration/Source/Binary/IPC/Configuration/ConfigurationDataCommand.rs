//! # LibraryMountain::Binary::IPC::Configuration::ConfigurationDataCommand: configuration data commands
//!
//! ## Contract
//!
//! - `GetConfigurationData::GetConfigurationData(app) -> Result<Value,
//!   String>`: loads the current Wind configuration data through
//!   `ConfigurationBridge`.
//! - `SaveConfigurationData::SaveConfigurationData(app, config_data) ->
//!   Result<(), String>`: persists configuration data through
//!   `ConfigurationBridge`.
//! - Refuses load, validation and persistence failures with bridge error
//!   strings (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Delegates all validation and file access to `ConfigurationBridge`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Loads the current configuration data.
pub mod GetConfigurationData;

/// Persists configuration data supplied by Wind.
pub mod SaveConfigurationData;
