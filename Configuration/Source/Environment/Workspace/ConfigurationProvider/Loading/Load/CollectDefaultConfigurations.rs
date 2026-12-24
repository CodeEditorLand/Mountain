//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Load::CollectDefaultConfigurations: leaf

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

use super::Fn::Fn as Fn;
use super::InsertDottedDefault::Fn as InsertDottedDefault;
/// Collects default configurations from all installed extensions.
///
/// Reads each extension's `contributes.configuration` entry and pulls the
/// `default` value out of every property declaration. Stock VS Code extensions
/// (vscode.git, vscode.npm, gitlens, etc.) declare their settings via the
/// `properties` map shape:
///
/// ```jsonc
/// "contributes": {
///   "configuration": {
///     "title": "Git",
///     "properties": {
///       "git.enabled":                 { "type": "boolean", "default": true,  "description": "..." },
///       "git.path":                    { "type": ["string","array"], "default": null, "description": "..." },
///       "git.autoRepositoryDetection": { "type": ["boolean","string"], "default": true, "description": "..." }
///     }
///   }
/// }
/// ```
///
/// `contributes.configuration` accepts both a single object and an array of
/// objects (older multi-section schema), so both shapes are walked and
/// `properties` is read from each block. Dotted keys (`git.enabled`) are split
/// into a nested map shape so callers using `InspectConfigurationValue`'s
/// `path.split('.').try_fold(...)` land on the right node.
pub(in crate::Environment::Workspace::ConfigurationProvider) fn Fn(
	application_state:&crate::ApplicationState::State::ApplicationState::Struct,
) -> Result<Value, Error_Common::Enum> {
	let mut default_config = Map::new();

	let Extensions:std::collections::HashMap<String, crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct> = application_state
		.Extension
		.ScannedExtensions
		.ScannedExtensions
		.range_cloned::<String, _>(..)
		.collect();

	for Extension in Extensions.values() {
		let contributes = M!(Let_Some(&Extension.Contributes, contributes, {
			continue;
		}));

		let configuration = M!(Let_Some(
			M!(contributes |> Key("configuration")),
			configuration,
			{
				continue;
			}
		));

		// Walk EITHER an array of {properties} blocks OR a single one.
		let blocks:Vec<&Value> = match M!(configuration |> Arrayed) {
			Some(array) => array.iter().collect(),

			None => {
				vec![configuration]
			},
		};

		for block in blocks {
			let properties = M!(Let_Some(
				M!(block |> Key("properties") |> Objected),
				properties,
				{
					continue;
				}
			));

			for (DottedKey, Schema) in properties {
				InsertDottedDefault(
					&mut default_config,
					DottedKey,
					M!(Let_Some(M!(Schema |> Key("default")), default, {
						continue;
					}))
					.clone(),
				);
			}
		}
	}

	Ok(Value::Object(default_config))
}
