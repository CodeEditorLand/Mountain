//! # LibraryMountain::ApplicationState::DTO::Marker::MarkerDataDTO::Warning: Warning

impl Struct {

	/// Creates a simple warning marker at a single 1-based position.
	pub fn Warning(Message:String, LineNumber:u32, Column:u32) -> Self {
		Self {
			EndColumn:Column,

			EndLineNumber:LineNumber,

			Message,

			Severity:MarkerSeverity::Warning as u32,

			StartColumn:Column,

			StartLineNumber:LineNumber,
			..Default::default()
		}
	}
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use crate::ApplicationState::DTO::Marker::{
	MarkerDataDTO::Struct,
	MarkerSeverity::Enum as MarkerSeverity,
};
