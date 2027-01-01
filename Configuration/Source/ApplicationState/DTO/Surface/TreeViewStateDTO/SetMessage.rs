//! # LibraryMountain::ApplicationState::DTO::Surface::TreeViewStateDTO::SetMessage: SetMessage

impl SurfaceTreeViewStateDTO {

	/// Sets the UI message with validation.
	///
	/// # Errors
	///
	/// Returns an error when `Message` exceeds 1,024 bytes.
	pub fn SetMessage(&mut self, Message:String) -> Result<(), String> {
		if Message.len() > MaxMessageLength {
			return Err(format!(
				"Message exceeds maximum length of {} bytes",

				MaxMessageLength
			));
		}

		self.Message = Some(Message);

		Ok(())
	}
}

use std::sync::Arc;

use Common::{TreeView, TreeView::Provider::TreeViewProviderTrait as _};

use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::{
	SurfaceTreeViewStateDTO,
	Support::MaxMessageLength::Const as MaxMessageLength,
};
