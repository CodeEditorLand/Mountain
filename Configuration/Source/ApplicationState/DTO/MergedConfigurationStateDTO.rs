//! # LibraryMountain::ApplicationState::DTO::MergedConfigurationStateDTO: merged configuration view
//!
//! ## Contract
//!
//! - `Create(<Data>) -> MergedConfigurationStateDTO`: wraps the merged JSON
//!   value.
//! - `GetValue(<Section>) -> Value`: reads the dot-separated path, returning
//!   the whole value for `None` and `Value::Null` when absent or too deep.
//! - `SetValue(<Section>, <Value>) -> Result<(), String>`: writes the
//!   dot-separated path, creating nested objects as needed.
//! - `GetBool`/`GetNumber`/`GetString`: typed reads with a default fallback.
//! - Refuses a path with more than 50 dots in `GetValue` (returns `Null`) and
//!   `SetValue` (returns `Err`) (mechanism: `match` / `Result`).
//!
//! ## Limits
//!
//! - Depth is the number of dots, not segments: a 50-dot path (51 segments) is
//!   allowed.
//! - `SetValue` does not reject an empty `Section`: splitting `""` yields one
//!   empty key and replaces the root value.

use serde::{Deserialize, Serialize};

use serde_json::Value;

use crate::dev_log;

/// Maximum configuration depth to prevent stack overflow from deeply nested
/// paths
const MaxConfigurationDepth:usize = 50;

/// The final effective configuration after merging settings from all sources
/// (default, user, workspace, folder).
///
/// This merged view is what application features query.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct MergedConfigurationStateDTO {

	/// Merged configuration data from all sources
	pub Data:Value,
}

impl MergedConfigurationStateDTO {

	/// Creates a new `MergedConfigurationStateDTO` from a `serde_json::Value`.
	pub fn Create(Data:Value) -> Self { Self { Data } }

	/// Gets a specific value from the configuration using a dot-separated path.
	/// If the section is `None`, returns the entire configuration object.
	pub fn GetValue(&self, Section:Option<&str>) -> Value {
		match Section {
			Some(Path) => {
				let Depth = Path.matches('.').count();

				if Depth > MaxConfigurationDepth {
					dev_log!(
						"config",

						"warn: configuration path depth {} exceeds maximum of \
						 {}",
						Depth,

						MaxConfigurationDepth
					);

					return Value::Null;
				}

				Path.split('.')
					.try_fold(&self.Data, |Node, Key| Node.get(Key))
					.unwrap_or(&Value::Null)
					.clone()
			},

			None => self.Data.clone(),
		}
	}

	/// Sets a value in the configuration using a dot-separated path, creating
	/// nested objects as needed.
	///
	/// # Errors
	///
	/// Returns an error when the path has more than 50 dots.
	pub fn SetValue(
		&mut self,

		Section:&str,

		Value:Value,
	) -> Result<(), String> {
		let Depth = Section.matches('.').count();

		if Depth > MaxConfigurationDepth {
			return Err(format!(
				"Configuration path depth {} exceeds maximum of {}",

				Depth, MaxConfigurationDepth
			));
		}

		let Keys:Vec<&str> = Section.split('.').collect();

		if Keys.is_empty() {
			return Err("Section path cannot be empty".to_string());
		}

		// Navigate or create nested structure

		Self::SetValueRecursive(&mut self.Data, &Keys, 0, Value);

		Ok(())
	}

	/// Recursively navigates and sets values in nested structure.
	fn SetValueRecursive(
		Data:&mut Value,

		Keys:&[&str],

		Index:usize,

		Value:Value,
	) {
		if Index == Keys.len() - 1 {
			// At final key, set the value
			*Data = Value;
		} else {
			match Data.as_object_mut() {
				Some(Map) => {
					// Get or create nested object
					Map.entry(Keys[Index]).or_insert_with(|| {
						Value::Object(serde_json::Map::new())
					});

					match Map.get_mut(Keys[Index]) {
						Some(Nested) => {
							Self::SetValueRecursive(
								Nested,

								Keys,

								Index + 1,

								Value,
							);
						},

						None => {},
					}
				},

				_ => {},
			}
		}
	}

	/// Gets a boolean value from configuration with a default fallback.
	pub fn GetBool(&self, Section:&str, Default:bool) -> bool {
		self.GetValue(Some(Section)).as_bool().unwrap_or(Default)
	}

	/// Gets a numeric value from configuration with a default fallback.
	pub fn GetNumber(&self, Section:&str, Default:f64) -> f64 {
		self.GetValue(Some(Section)).as_f64().unwrap_or(Default)
	}

	/// Gets a string value from configuration with a default fallback.
	pub fn GetString(&self, Section:&str, Default:&str) -> String {
		self.GetValue(Some(Section)).as_str().unwrap_or(Default).to_string()
	}
}
