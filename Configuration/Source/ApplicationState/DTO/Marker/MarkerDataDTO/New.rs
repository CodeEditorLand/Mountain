//! # LibraryMountain::ApplicationState::DTO::Marker::MarkerDataDTO::New: New

impl Struct {
	/// Creates a new `Struct` with validation.
	///
	/// # Errors
	///
	/// Returns an error when the severity is 0 or above 8, the message exceeds
	/// 10,000 bytes, the start line is after the end line, or the start column
	/// is after the end column on the same line.
	pub fn New(
		Severity:u32,

		Message:String,

		StartLineNumber:u32,

		StartColumn:u32,

		EndLineNumber:u32,

		EndColumn:u32,
	) -> Result<Self, String> {
		// Validate severity range
		if Severity > 8 || Severity == 0 {
			return Err(
				"Invalid severity value: must be 1, 2, 4, or 8".to_string()
			);
		}

		// Validate message length
		if Message.len() > MaxMarkerMessageLength {
			return Err(format!(
				"Message exceeds maximum length of {} bytes",
				MaxMarkerMessageLength
			));
		}

		// Validate position consistency
		if StartLineNumber > EndLineNumber {
			return Err("Start line number cannot be greater than end line \
			            number"
				.to_string());
		}

		// Validate column consistency within same line
		if StartLineNumber == EndLineNumber && StartColumn > EndColumn {
			return Err("Start column cannot be greater than end column on \
			            the same line"
				.to_string());
		}

		Ok(Self {
			Code:None,
			EndColumn,
			EndLineNumber,
			Message,
			ModelVersionID:None,
			Origin:None,
			RelatedInformation:None,
			Severity,
			Source:None,
			StartColumn,
			StartLineNumber,
			Tags:None,
		})
	}
}

use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::ApplicationState::DTO::Marker::MarkerSeverity::Enum as MarkerSeverity;
use crate::ApplicationState::DTO::Marker::MarkerDataDTO::Struct;
use crate::ApplicationState::DTO::Marker::MarkerDataDTO::MaxMarkerMessageLength::Const as MaxMarkerMessageLength;
