//! # LibraryMountain::IPC::ConfigurationBridge: Wind/Mountain configuration sync
//!
//! ## Contract
//!
//! - `Struct::new(runtime) -> Self`: wraps the runtime handle.
//! - `GetWindDesktopConfiguration() ->` `Result<WindDesktopConfiguration,
//!   String>`: reads Mountain's configuration and converts it through
//!   `WindServiceAdapter::ConvertToWindConfiguration`.
//! - `UpdateConfigurationFromWind(wind_config) -> Result<(), String>`: converts
//!   the Wind payload to a Mountain JSON object and writes every top-level key
//!   to the user target.
//! - `SynchronizeConfiguration() -> Result<(), String>`: reads Mountain's
//!   configuration, converts it and sends it to Wind through the IPC server.
//! - `WindConfigurationChange(new_config) -> Result<(), String>`: parses a Wind
//!   configuration value and applies it as an update.
//! - `GetConfigurationStatus() -> Result<ConfigurationStatus, String>`: reports
//!   key names, non-null validity and the current millisecond timestamp.
//! - `MUST` reject a configuration that is not a JSON object, has an empty key,
//!   or fails per-key type/range validation (`ValidateConfiguration`), and
//!   `MUST NOT` write any key before validation passes.
//! - Refuses a configuration write when `ValidateConfiguration` returns `false`
//!   (mechanism: `Result` via `M!(Guard(...))`).
//! - Refuses a Wind configuration whose `zoom_level` is outside `-8.0..=9.0` or
//!   `font_size` outside `6.0..=100.0`, whose `is_packaged`/`enable_feature` is
//!   not a boolean, whose `theme`/`platform`/`arch` is not a non-empty string,
//!   or whose other value is `null` (mechanism: `ValidateConfiguration` match).
//! - Refuses synchronization when no Tauri IPC server is registered in state
//!   (mechanism: `Result` error `"IPC Server not found"`).
//! - Tauri commands under the `Commands` category
//!   (`MountainGetWindDesktopConfiguration`,
//!   `MountainUpdateConfigurationFromWind`, `MountainSynchronizeConfiguration`,
//!   `MountainGetConfigurationStatus`, `GetConfigurationData`,
//!   `SaveConfigurationData`) each return `Err("ApplicationRunTime not found")`
//!   when the runtime is absent (mechanism: `match` on `try_state`).
//! - `MUST` fall back to `"wind-machine-fallback"` / `"wind-session-fallback"`
//!   when machine or session ID generation fails.
//!
//! ## Limits
//!
//! - Conversion failures in `GetWindDesktopConfiguration` and
//!   `SynchronizeConfiguration` propagate as errors; they do not fall back to
//!   defaults.
//! - Machine ID generation reads `system_profiler` on macOS, `wmic` on Windows
//!   and `/etc/machine-id` or `/var/lib/dbus/machine-id` on Linux, falling back
//!   to hostname plus millisecond timestamp; other targets use the fallback
//!   only.
//! - Session IDs are the first 16 lowercase hex characters of a SHA-256 hash
//!   prefixed with `session-`; they are not a security boundary.
//! - `GetConfigurationStatus` sets `is_valid` from non-null only; it does not
//!   run `ValidateConfiguration`.
//! - The Tauri command names are wire names pinned by Sky and are not renamed.
//! - `Cohesive mechanism:` the bridge methods and the `mountain_*` commands
//!   share the runtime handle and the Wind/Mountain conversion path.

pub mod Config;

pub mod Sync;

pub mod Status;

pub mod Identity;

/// Configuration bridge that handles Wind's desktop configuration needs
pub struct IPCConfigurationBridge {

	/// Runtime handle used to reach the configuration provider and IPC server.
	runtime:Arc<ApplicationRunTime>,
}

pub mod ConfigurationStatus;

pub mod Commands;

use std::sync::Arc;

use Common::{
	Configuration,
	Configuration::{
		DTO::{Overrides, Target},
		Provider::ConfigurationProvider as _,
	},
	Environment::Requires::EnvironmentRequires as _,
};

use serde::{Deserialize, Serialize};

use tauri::Manager;

use crate::{
	IPC::{
		ConfigurationBridge::IPCConfigurationBridge as ConfigurationBridge,
		WindServiceAdapters::{
			WindDesktopConfiguration::WindServiceAdaptersWindDesktopConfiguration as WindDesktopConfiguration,
			WindServiceAdapter::WindServiceAdaptersWindServiceAdapter as WindServiceAdapter,
		},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
