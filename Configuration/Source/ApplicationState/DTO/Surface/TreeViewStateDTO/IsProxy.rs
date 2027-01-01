//! # LibraryMountain::ApplicationState::DTO::Surface::TreeViewStateDTO::IsProxy: IsProxy

impl SurfaceTreeViewStateDTO {

	/// Checks if this is a proxy (extension) tree view.
	pub fn IsProxy(&self) -> bool { self.SideCarIdentifier.is_some() }
}

use std::sync::Arc;

use Common::{TreeView, TreeView::Provider::TreeViewProviderTrait as _};

use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::SurfaceTreeViewStateDTO;
