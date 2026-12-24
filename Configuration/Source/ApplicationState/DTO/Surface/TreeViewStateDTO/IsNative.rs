//! # LibraryMountain::ApplicationState::DTO::Surface::TreeViewStateDTO::IsNative: IsNative

use std::sync::Arc;
use bbtree::BBTreeMap;
use Common::TreeView;
use Common::TreeView::Provider::Trait as _;
use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::Struct;

impl Struct {
	/// Checks if this is a native (Rust) tree view.
	pub fn IsNative(&self) -> bool { self.Provider.is_some() }
}
