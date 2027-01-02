//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Paths::ResourceURLOf: parses a serialized resource override (URI payload DTO, `{ external }`, `{ value }` or a URI string) into a URL

/// Parses a serialized resource override (URI payload DTO, `{ external }`,
/// `{ value }` or a URI string) into a URL.
pub(crate) fn Fn(Resource: Option<&Value>) -> Option<url::Url> {
	match Resource? {
		Value::String(Text) => url::Url::parse(Text).ok(),

		Value::Object(Object) => {
			if let Some(External) =
				Object.get("external").and_then(Value::as_str)
			{
				if !External.is_empty() {
					return url::Url::parse(External).ok();
				}
			}

			if let Some(Text) = Object.get("value").and_then(Value::as_str) {
				if !Text.is_empty() {
					return url::Url::parse(Text).ok();
				}
			}

			let Scheme =
				Object.get("scheme").and_then(Value::as_str).unwrap_or("file");

			let Authority =
				Object.get("authority").and_then(Value::as_str).unwrap_or("");

			let Path = Object.get("path").and_then(Value::as_str).unwrap_or("");

			let Text = if Authority.is_empty() {
				format!("{}:{}", Scheme, Path)
			} else {
				format!("{}://{}{}", Scheme, Authority, Path)
			};

			url::Url::parse(&Text).ok()
		},

		_ => None,
	}
}

use std::{
	path::PathBuf,
	sync::{Arc, Mutex, OnceLock},
	time::{Duration, Instant},
};

use Common::{
	Effect::RunTime::EffectRunTime as _,
	Error::Common as Error_Common,
	FileSystem::ReadFile::Fn as ReadFile,
};
use serde_json::{Map, Value};
use tauri::Manager;

use crate::{
	ApplicationState::DTO::Workspace::{
		MergedConfigurationStateDTO::WorkspaceMergedConfigurationStateDTO as MergedConfigurationStateDTO,
		WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	},
	Environment::Utility,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
