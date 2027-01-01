//! # LibraryMountain::ApplicationState::DTO::Surface::TreeViewStateDTO::SetExpanded: SetExpanded

impl SurfaceTreeViewStateDTO {
	/// Records whether the tree item under `Handle` is expanded.
	///
	/// Matches upstream `ExtHostTreeView.setExpanded`
	/// (`extHostTreeViews.ts:271-277`): expansion is per item handle and is
	/// replaced by the latest event.
	pub fn SetExpanded(&mut self, Handle: &str, Expanded: bool) {
		let _ = self.ExpandedNodes.insert(Handle.to_string(), Expanded);
	}
}

use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::SurfaceTreeViewStateDTO;
