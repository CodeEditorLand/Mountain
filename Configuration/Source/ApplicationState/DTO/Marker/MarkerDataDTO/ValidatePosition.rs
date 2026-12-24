//! # LibraryMountain::ApplicationState::DTO::Marker::MarkerDataDTO::ValidatePosition: ValidatePosition

impl Struct {
	/// Validates the marker's position data.
	///
	/// # Errors
	///
	/// Returns an error when the start line is after the end line, or the
	/// start column is after the end column on the same line.
	pub fn ValidatePosition(&self) -> Result<(), String> {
		if self.StartLineNumber > self.EndLineNumber {
			return Err("Start line number cannot be greater than end line \
			            number"
				.to_string());
		}

		if self.StartLineNumber == self.EndLineNumber
			&& self.StartColumn > self.EndColumn
		{
			return Err("Start column cannot be greater than end column on \
			            the same line"
				.to_string());
		}

		Ok(())
	}
}

use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::ApplicationState::DTO::Marker::MarkerSeverity::Enum as MarkerSeverity;
use crate::ApplicationState::DTO::Marker::MarkerDataDTO::Struct;
