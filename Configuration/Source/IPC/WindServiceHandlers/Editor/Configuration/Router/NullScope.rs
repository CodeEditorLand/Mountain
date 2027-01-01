//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Configuration::Router::NullScope::Fn: NullScope

/// Builds the all-null scope object answered when inspection fails.
pub(super) fn Fn() -> Value {

	json!({
		"defaultValue": Value::Null,
		"memoryValue": Value::Null,
		"userValue": Value::Null,
		"value": Value::Null,
		"workspaceFolderValue": Value::Null,
		"workspaceValue": Value::Null,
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
