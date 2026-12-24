//! # LibraryMountain::Binary::IPC::Configuration: configuration Tauri commands
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
//!
//! ## Contract
//!
//! - Declares the configuration command modules: `WorkbenchConfigurationCommand`,
//!   `WindConfigurationCommand`, `ConfigurationUpdateCommand`,
//!   `ConfigurationSyncCommand`, `ConfigurationStatusCommand` and
//!   `ConfigurationDataCommand`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its command.

/// Build and return the initial Sky sandbox configuration as JSON.
pub mod WorkbenchConfigurationCommand;

/// Return the Wind desktop configuration for frontend initialisation.
pub mod WindConfigurationCommand;

/// Apply configuration updates from Wind.
pub mod ConfigurationUpdateCommand;

/// Trigger configuration synchronisation across sources.
pub mod ConfigurationSyncCommand;

/// Return the current configuration status, validation and pending changes.
pub mod ConfigurationStatusCommand;

/// Load and save Wind configuration data.
pub mod ConfigurationDataCommand;
