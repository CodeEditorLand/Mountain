//! # LibraryMountain::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::SetValue: SetValue

impl WorkspaceMergedConfigurationStateDTO {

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

		// Navigate or create nested structure

		Self::SetValueRecursive(
			&mut self.Data,

			&{
				let Eliminated:Vec<&str> = Section.split('.').collect();

				Eliminated
			},

			0,

			Value,
		);

		Ok(())
	}
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use crate::{
	ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::{
		WorkspaceMergedConfigurationStateDTO,
		Support::MaxConfigurationDepth::Const as MaxConfigurationDepth,
	},
	dev_log,
};
