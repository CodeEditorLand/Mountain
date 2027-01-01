//! # LibraryMountain::ApplicationState::DTO::Surface::TreeViewStateDTO::SetDescription: SetDescription

impl SurfaceTreeViewStateDTO {
	/// Sets the description with validation.
	///
	/// # Errors
	///
	/// Returns an error when `Description` exceeds 512 bytes.
	pub fn SetDescription(
		&mut self,

		Description: String,
	) -> Result<(), String> {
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

use std::sync::Arc;

use Common::{TreeView, TreeView::Provider::TreeViewProviderTrait as _};

use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::{
	Support::MaxDescriptionLength::Const as MaxDescriptionLength,
	SurfaceTreeViewStateDTO,
};
