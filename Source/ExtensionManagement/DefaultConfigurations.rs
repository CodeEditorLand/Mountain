//! Collects default configuration values contributed by all scanned
//! extensions. Walks each extension's `contributes.configuration.properties`
//! tree, handles `properties`-nested sub-objects recursively, and merges
//! everything into a single flat `{key → defaultValue}` JSON object.
//!
//! Circular-reference detection prevents infinite recursion on malformed
//! extension manifests.

use CommonLibrary::Error::Common;
use serde_json::{Map, Value};

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	Environment::Utility,
};

/// Merge default configuration values from all scanned extensions into one
/// flat `{key → defaultValue}` JSON object. Keys use dot-notation
/// (e.g. `editor.fontSize`). Sub-`properties` objects are recursed into.
pub fn CollectDefaultConfigurations(
	State:&ApplicationState,
) -> Result<Value, Common::Enum> {
	let mut MergedDefaults = Map::new();

	let Extensions = State.Extension.ScannedExtensions.ScannedExtensions.lock();

	for Extension in Extensions.values() {
		match Extension.Contributes.as_ref().and_then(|v| v.as_object()) {
			Some(contributes) => {
				match contributes
					.get("configuration")
					.and_then(|v| v.as_object())
				{
					Some(configuration) => {
						match configuration
							.get("properties")
							.and_then(|v| v.as_object())
						{
							Some(properties) => {
								process_configuration_properties(
									&mut MergedDefaults,
									"",
									properties,
									&mut Vec::new(),
								)?;
							},

							None => {},
						}
					},

					None => {},
				}
			},

			None => {},
		}
	}

	Ok(Value::Object(MergedDefaults))
}

/// Recursively process `contributes.configuration.properties` nodes.
/// - Leaf nodes with a `"default"` field contribute their value directly.
/// - Inner nodes with a `"properties"` field are recursed with the accumulated
///   dot-notation path.
/// - `visited_keys` guards against circular references.
pub fn process_configuration_properties(
	merged_defaults:&mut Map<String, Value>,

	current_path:&str,

	properties:&Map<String, Value>,

	visited_keys:&mut Vec<String>,
) -> Result<(), Common::Enum> {
	for (key, value) in properties {
		let full_path = if current_path.is_empty() {
			key.clone()
		} else {
			format!("{}.{}", current_path, key)
		};

		if visited_keys.contains(&full_path) {
			return Err(Common::Enum::Unknown {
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
				match prop_details.get("properties").and_then(|v| v.as_object())
				{
					Some(nested_properties) => {
						process_configuration_properties(
							merged_defaults,
							&full_path,
							nested_properties,
							visited_keys,
						)?;
					},

					_ => {
						match prop_details.get("default") {
							Some(default_value) => {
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

		visited_keys.retain(|k| k != &full_path);
	}

	Ok(())
}
