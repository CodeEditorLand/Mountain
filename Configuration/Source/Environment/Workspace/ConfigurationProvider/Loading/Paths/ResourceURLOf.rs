//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Paths::ResourceURLOf: leaf

use std::{
	collections::HashMap,
	path::PathBuf,
	sync::{Arc, Mutex, OnceLock},
	time::{Duration, Instant},
};
use bbtree::unsync::BBTreeMap;
use Common::{
	Effect::RunTime::Trait as _,
	Error::Common as Error_Common,
	FileSystem::ReadFile::Fn as ReadFile,
};
use serde_json::{Map, Value};
use tauri::Manager;
use crate::{
	ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO,
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
	Environment::Utility,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use super::super::Load::Fn::Fn as Fn;
/// Parses a serialized resource override (URI payload DTO, `{ external }`,
/// `{ value }` or a URI string) into a URL.
pub(in crate::Environment::Workspace::ConfigurationProvider) fn Fn(Resource:Option<&Value>) -> Option<url::Url> {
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
