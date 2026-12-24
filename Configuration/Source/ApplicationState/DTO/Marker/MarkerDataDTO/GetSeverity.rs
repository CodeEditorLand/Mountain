//! # LibraryMountain::ApplicationState::DTO::Marker::MarkerDataDTO::GetSeverity: GetSeverity

use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::ApplicationState::DTO::Marker::MarkerSeverity::Enum as MarkerSeverity;
use crate::ApplicationState::DTO::Marker::MarkerDataDTO::Struct;

impl Struct {
	/// Gets the severity as a `MarkerSeverity` enum if valid; returns `None`
	/// for any other value.
	pub fn GetSeverity(&self) -> Option<MarkerSeverity> {
		match self.Severity {
			8 => Some(MarkerSeverity::Error),

			4 => Some(MarkerSeverity::Warning),

			2 => Some(MarkerSeverity::Information),

			1 => Some(MarkerSeverity::Hint),

			_ => None,
		}
	}
}
