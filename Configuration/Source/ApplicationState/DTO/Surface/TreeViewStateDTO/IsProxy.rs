//! # LibraryMountain::ApplicationState::DTO::Surface::TreeViewStateDTO::IsProxy: IsProxy

impl Struct {
	/// Checks if this is a proxy (extension) tree view.
	pub fn IsProxy(&self) -> bool { self.SideCarIdentifier.is_some() }
}

use std::sync::Arc;
use bbtree::BBTreeMap;
use Common::TreeView;
use Common::TreeView::Provider::Trait as _;
use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::Struct;
