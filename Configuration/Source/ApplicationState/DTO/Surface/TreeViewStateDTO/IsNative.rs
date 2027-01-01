//! # LibraryMountain::ApplicationState::DTO::Surface::TreeViewStateDTO::IsNative: IsNative

impl SurfaceTreeViewStateDTO {

	/// Checks if this is a native (Rust) tree view.
	pub fn IsNative(&self) -> bool { self.Provider.is_some() }
}

use std::sync::Arc;

use Common::{TreeView, TreeView::Provider::TreeViewProviderTrait as _};

use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::SurfaceTreeViewStateDTO;
