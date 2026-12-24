//! # LibraryMountain::ApplicationState::DTO::Surface::TreeViewStateDTO::SetDescription: SetDescription

use std::sync::Arc;
use bbtree::BBTreeMap;
use Common::TreeView;
use Common::TreeView::Provider::Trait as _;
use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::Struct;
use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::Support::MaxDescriptionLength::Const as MaxDescriptionLength;

impl Struct {
	/// Sets the description with validation.
	///
	/// # Errors
	///
	/// Returns an error when `Description` exceeds 512 bytes.
	pub fn SetDescription(&mut self, Description:String) -> Result<(), String> {
		if Description.len() > MaxDescriptionLength {
			return Err(format!(
				"Description exceeds maximum length of {} bytes",
				MaxDescriptionLength
			));
		}

		self.Description = Some(Description);

		Ok(())
	}
}
