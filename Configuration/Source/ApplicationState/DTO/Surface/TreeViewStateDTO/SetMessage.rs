//! # LibraryMountain::ApplicationState::DTO::Surface::TreeViewStateDTO::SetMessage: SetMessage

use std::sync::Arc;
use bbtree::BBTreeMap;
use Common::TreeView;
use Common::TreeView::Provider::Trait as _;
use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::Struct;
use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::Support::MaxMessageLength::Const as MaxMessageLength;

impl Struct {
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
