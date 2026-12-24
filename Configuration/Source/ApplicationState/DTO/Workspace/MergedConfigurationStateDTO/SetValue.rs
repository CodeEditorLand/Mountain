//! # LibraryMountain::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::SetValue: SetValue

use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::dev_log;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Support::MaxConfigurationDepth::Const as MaxConfigurationDepth;

impl Struct {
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
}
