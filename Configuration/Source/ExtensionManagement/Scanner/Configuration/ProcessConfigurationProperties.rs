//! # LibraryMountain::ExtensionManagement::Scanner::Configuration::ProcessConfigurationProperties: ProcessConfigurationProperties

/// RECURSIVE CONFIGURATION PROCESSING: Handle nested object structures
pub(in crate::ExtensionManagement::Scanner) fn Fn(
	merged_defaults:&mut serde_json::Map<String, Value>,

	current_path:&str,

	properties:&serde_json::Map<String, Value>,

	visited_keys:&mut Vec<String>,
) -> Result<(), Error_Common::Enum> {

	for (key, value) in properties {
		// Build the full path for this property
		let full_path = if current_path.is_empty() {
			key.clone()
		} else {
			format!("{}.{}", current_path, key)
		};

		// Check for circular references
		if visited_keys.contains(&full_path) {
			return Err(Error_Common::Enum::Unknown {
				Description:format!(
					"Circular reference detected in configuration properties: \
					 {}",
					full_path
				),
			});
		}

		visited_keys.push(full_path.clone());

		match value.as_object() {
			Some(prop_details) => {
				// Check if this is a nested object structure
				match M!(prop_details |> Key("properties") |> Objected) {
					Some(nested_properties) => {
						// Recursively process nested properties
						super::ProcessConfigurationProperties::Fn(
							merged_defaults,

							&full_path,

							nested_properties,

							visited_keys,
						)?;
					},

					_ => {
						match M!(prop_details |> Key("default")) {
							Some(default_value) => {
								// Handle regular property with default value
								merged_defaults.insert(
									full_path.clone(),

									default_value.clone(),
								);
							},

							_ => {},
						}
					},
				}
			},

			None => {},
		}

		// Remove current key from visited keys
		visited_keys.retain(|k| k != &full_path);
	}

	Ok(())
}

use std::{cmp::Ordering, path::PathBuf, sync::Arc};

use Common::{
	Effect::RunTime::Trait as _,
	Error::Common as Error_Common,
	FileSystem::{
		DTO::Type,
		ReadDirectory::Fn as ReadDirectory,
		ReadFile::Fn as ReadFile,
	},
	Probe::ExtensionScan,
};

use futures::future::join_all;

use serde_json::{Map, Value};

use tauri::Manager;

use crate::{
	ApplicationState::{
		DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
		State::ApplicationState::Struct as ApplicationState,
	},
	Environment::Utility,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
