//! # LibraryMountain::ApplicationState::DTO::Surface::WebviewStateDTO::UpdateTitle: UpdateTitle

impl SurfaceWebviewStateDTO {

	/// Updates the Webview title with validation.
	///
	/// # Errors
	///
	/// Returns an error when `Title` exceeds 256 bytes.
	pub fn UpdateTitle(&mut self, Title:String) -> Result<(), String> {
		if Title.len() > MaxTitleLength {
			return Err(format!(
				"Title exceeds maximum length of {} bytes",

				MaxTitleLength
			));
		}

		self.Title = Title;

		Ok(())
	}
}

use Common::Webview::DTO;

use serde::{Deserialize, Serialize};

use serde_json::Value;

use crate::ApplicationState::DTO::Surface::WebviewStateDTO::{
	SurfaceWebviewStateDTO,
	Support::MaxTitleLength::Const as MaxTitleLength,
};
