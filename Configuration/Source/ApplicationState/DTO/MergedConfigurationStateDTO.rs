//! # LibraryMountain::ApplicationState::DTO::MergedConfigurationStateDTO: merged configuration view
//!
//! ## Contract
//!
//! - `Create(<Data>) -> MergedConfigurationStateDTO`: wraps the merged JSON
//!   value.
//! - `GetValue(<Section>) -> Value`: reads the dot-separated path, returning
//!   the whole value for `None` and `Value::Null` when absent or too deep.
//! - `SetValue(<Section>, <Value>) -> Result<(), String>`: writes the
//!   dot-separated path into the nested tree, creating intermediate objects as
//!   needed and replacing non-object intermediate nodes; the final segment is
//!   stored as a property of its parent object (a path `a.b` sets
//!   `Data["a"]["b"]`, never replaces `Data["a"]`).
//! - `GetBool`/`GetNumber`/`GetString`: typed reads with a default fallback.
//! - Refuses a path with more than 50 dots in `GetValue` (returns `Null`) and
//!   `SetValue` (returns `Err`); `SetValue` also refuses an empty path with
//!   `Err` (mechanism: `match` / `Result`).
//!
//! ## Limits
//!
//! - Depth is the number of dots, not segments: a 50-dot path (51 segments) is
//!   allowed.
//! - `SetValue` splits on every dot, so an empty segment (`a..b`) is stored
//!   under an empty-string key rather than rejected.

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
	/// Returns an error when the path is empty or has more than 50 dots.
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

		if Section.is_empty() {
			return Err("Section path cannot be empty".to_string());
		}

		let Keys:Vec<&str> = Section.split('.').collect();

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
		if !Data.is_object() {
			// A scalar/array intermediate node cannot hold a child key;
			// replace it with a fresh object, matching `SetDottedValue`.
			*Data = Value::Object(serde_json::Map::new());
		}

		let Some(Map) = Data.as_object_mut() else {
			return;
		};

		let Key = Keys[Index];

		if Index == Keys.len() - 1 {
			// At the final segment, insert the value under its parent key;
			// replacing the parent node would drop the key itself.
			Map.insert(Key.to_string(), Value);

			return;
		}

		// Get or create the nested object for the next segment.
		let Nested = Map
			.entry(Key.to_string())
			.or_insert_with(|| Value::Object(serde_json::Map::new()));

		if !Nested.is_object() {
			*Nested = Value::Object(serde_json::Map::new());
		}

		Self::SetValueRecursive(Nested, Keys, Index + 1, Value);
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

#[cfg(test)]
mod Test {
	use super::*;
	use serde_json::json;

	#[test]
	fn Set_Value_Writes_Nested_Leaf_And_Keeps_Parent() {
		let mut Dto = MergedConfigurationStateDTO::Create(json!({}));

		Dto.SetValue("editor.fontSize", json!(16))
			.expect("set leaf");

		assert_eq!(Dto.GetValue(Some("editor.fontSize")), json!(16));

		assert_eq!(
			Dto.GetValue(Some("editor")),
			json!({ "fontSize": 16 }),
			"the parent object must keep the leaf key"
		);

		Dto.SetValue("editor.tabSize", json!(4))
			.expect("set sibling");

		assert_eq!(
			Dto.GetValue(Some("editor")),
			json!({ "fontSize": 16, "tabSize": 4 })
		);
	}

	#[test]
	fn Set_Value_Replaces_Scalar_Intermediate_With_Object() {
		let mut Dto =
			MergedConfigurationStateDTO::Create(json!({ "editor": "on" }));

		Dto.SetValue("editor.fontSize", json!(14))
			.expect("set leaf");

		assert_eq!(Dto.GetValue(Some("editor.fontSize")), json!(14));

		assert_eq!(
			Dto.GetValue(Some("editor")),
			json!({ "fontSize": 14 })
		);
	}

	#[test]
	fn Set_Value_Rejects_Empty_Path() {
		let mut Dto = MergedConfigurationStateDTO::Create(json!({}));

		assert!(Dto.SetValue("", json!(1)).is_err());

		assert_eq!(Dto.GetValue(None), json!({}));
	}
}
