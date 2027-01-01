//! # LibraryMountain::ApplicationState::DTO::Surface::TreeViewStateDTO::SetTitle: SetTitle

impl SurfaceTreeViewStateDTO {

	/// Sets the title with validation.
	///
	/// # Errors
	///
	/// Returns an error when `Title` exceeds 256 bytes.
	pub fn SetTitle(&mut self, Title:String) -> Result<(), String> {
		if Title.len() > MaxTitleLength {
			return Err(format!(
				"Title exceeds maximum length of {} bytes",

				MaxTitleLength
			));
		}

		self.Title = Some(Title);

		Ok(())
	}
}

use std::sync::Arc;

use Common::{TreeView, TreeView::Provider::TreeViewProviderTrait as _};

use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::{
	SurfaceTreeViewStateDTO,
	Support::MaxTitleLength::Const as MaxTitleLength,
};
