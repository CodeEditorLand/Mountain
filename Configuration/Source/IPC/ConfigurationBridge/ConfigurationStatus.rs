
use std::sync::Arc;


use Common::{
	Configuration,
	Configuration::{
		DTO::{Overrides, Target},
		Provider::Trait as _,
	},
	Environment::Requires::Trait as _,
};

use serde::{Deserialize, Serialize};

use tauri::Manager;

use sha2::Digest;


use crate::{
	IPC::WindServiceAdapters::{
		WindDesktopConfiguration::Struct as WindDesktopConfiguration,
		WindServiceAdapter::Struct as WindServiceAdapter,
	},
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use crate::IPC::ConfigurationBridge::ConfigurationStatus::Struct as ConfigurationStatus;



/// Configuration status structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// Whether the configuration value is non-null.
	pub is_valid:bool,

	/// Current UNIX timestamp in milliseconds.
	pub last_sync:u64,

	/// Top-level configuration key names.
	pub configuration_keys:Vec<String>,
}
