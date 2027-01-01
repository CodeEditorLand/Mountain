//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Configuration::Router::ScopeObject::Fn: ScopeObject

/// Projects one inspected result into the scope object the workbench reads.
pub(super) fn Fn(
	Result: &Configuration::DTO::InspectResult::DTOInspectResult,
) -> Value {
	json!({
		"defaultValue": Result.DefaultValue,
		"memoryValue": Result.MemoryValue,
		"userValue": Result.UserValue,
		"value": Result.EffectiveValue,
		"workspaceFolderValue": Result.WorkSpaceFolderValue,
		"workspaceValue": Result.WorkSpaceValue,
	})
}

use std::sync::Arc;

use Common::{
	Configuration,
	Configuration::{
		DTO::{Overrides, Overrides::DTOOverrides},
		Inspector::ConfigurationInspector as _,
	},
	Environment::Requires::EnvironmentRequires as _,
};
use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Editor::Configuration::{
		EnvironmentGet::Fn as EnvironmentGet,
		Get::Fn as ConfigurationGet,
		Update::Fn as ConfigurationUpdate,
		Workbench::Fn as WorkbenchConfiguration,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
