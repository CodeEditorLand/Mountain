//! # LibraryMountain::ApplicationState::DTO::Surface::WebviewStateDTO::UpdateTitle: UpdateTitle

impl Struct {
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
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Support::MaxTitleLength::Const as MaxTitleLength;
