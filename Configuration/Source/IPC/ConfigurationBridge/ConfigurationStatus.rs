//! # LibraryMountain::IPC::ConfigurationBridge::ConfigurationStatus: configuration status structure

/// Configuration status structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigurationBridgeConfigurationStatus {
	/// Whether the configuration value is non-null.
	pub is_valid: bool,

	/// Current UNIX timestamp in milliseconds.
	pub last_sync: u64,

	/// Top-level configuration key names.
	pub configuration_keys: Vec<String>,
}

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
		ConfigurationBridge::ConfigurationStatus::ConfigurationBridgeConfigurationStatus as ConfigurationStatus,
		WindServiceAdapters::{
			WindDesktopConfiguration::WindServiceAdaptersWindDesktopConfiguration as WindDesktopConfiguration,
			WindServiceAdapter::WindServiceAdaptersWindServiceAdapter as WindServiceAdapter,
		},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
