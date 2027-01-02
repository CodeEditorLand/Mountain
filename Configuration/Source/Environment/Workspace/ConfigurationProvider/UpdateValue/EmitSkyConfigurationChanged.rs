//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::UpdateValue::EmitSkyConfigurationChanged: emits one `sky://configuration/changed` event for `Key`; failures are logged and swallowed

/// Emits one `sky://configuration/changed` event for `Key`; failures are
/// logged and swallowed.
pub(crate) fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	Key: &str,
) {
	let EmitPayload = json!({ "keys": [Key] });

	match LogSkyEmit(
		&Environment.ApplicationHandle,
		SkyEvent::Enum::ConfigurationChanged.AsStr(),
		EmitPayload,
	) {
		Err(Error) => {
			dev_log!(
				"config",
				"warn: [ConfigurationProvider] sky://configuration/changed \
				 emit failed: {}",
				Error
			);
		},

		Ok(_) => {},
	}
}

use std::{path::PathBuf, sync::Arc};

use Common::{
	Configuration::DTO::{Overrides, Target},
	Effect::RunTime::EffectRunTime as _,
	Error::Common as Error_Common,
	FileSystem::{
		ReadFile::Fn as ReadFile,
		WriteFileBytes::Fn as WriteFileBytes,
	},
	IPC::SkyEvent,
};
use serde_json::{Map, Value, json};
use tauri::Manager;

use crate::{
	Environment::Utility,
	IPC::SkyEmit::LogSkyEmit,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
