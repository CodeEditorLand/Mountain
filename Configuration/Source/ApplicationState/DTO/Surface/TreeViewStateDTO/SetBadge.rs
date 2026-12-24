//! # LibraryMountain::ApplicationState::DTO::Surface::TreeViewStateDTO::SetBadge: SetBadge

use std::sync::Arc;
use bbtree::BBTreeMap;
use Common::TreeView;
use Common::TreeView::Provider::Trait as _;
use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::Struct;
use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::Support::MaxBadgeLength::Const as MaxBadgeLength;

impl Struct {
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
