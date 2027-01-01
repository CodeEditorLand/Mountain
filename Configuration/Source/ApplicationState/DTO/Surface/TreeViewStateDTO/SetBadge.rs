//! # LibraryMountain::ApplicationState::DTO::Surface::TreeViewStateDTO::SetBadge: SetBadge

impl SurfaceTreeViewStateDTO {

	/// Sets the badge with validation.
	///
	/// # Errors
	///
	/// Returns an error when `Badge` exceeds 2,048 bytes.
	pub fn SetBadge(&mut self, Badge:String) -> Result<(), String> {
		if Badge.len() > MaxBadgeLength {
			return Err(format!(
				"Badge exceeds maximum length of {} bytes",

				MaxBadgeLength
			));
		}

		self.Badge = Some(Badge);

		Ok(())
	}
}

use std::sync::Arc;

use Common::{TreeView, TreeView::Provider::TreeViewProviderTrait as _};

use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::{
	SurfaceTreeViewStateDTO,
	Support::MaxBadgeLength::Const as MaxBadgeLength,
};
