//! # LibraryMountain::ApplicationState::DTO::Marker::MarkerDataDTO::SetSource: SetSource

use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::ApplicationState::DTO::Marker::MarkerSeverity::Enum as MarkerSeverity;
use crate::ApplicationState::DTO::Marker::MarkerDataDTO::Struct;
use crate::ApplicationState::DTO::Marker::MarkerDataDTO::MaxSourceLength::Const as MaxSourceLength;

impl Struct {
	/// Sets the source with length validation.
	///
	/// # Errors
	///
	/// Returns an error when `Source` exceeds 256 bytes.
	pub fn SetSource(&mut self, Source:String) -> Result<(), String> {
		if Source.len() > MaxSourceLength {
			return Err(format!(
				"Source exceeds maximum length of {} bytes",
				MaxSourceLength
			));
		}

		self.Source = Some(Source);

		Ok(())
	}
}
