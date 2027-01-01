//! # LibraryMountain::ApplicationState::DTO::Surface::TreeViewStateDTO::SetSelection: SetSelection

impl SurfaceTreeViewStateDTO {
	/// Replaces the ordered selected tree item handles.
	///
	/// Matches upstream `ExtHostTreeView.setSelectionAndFocus`
	/// (`extHostTreeViews.ts:279-285`): the selection event carries the
	/// complete selected handle list.
	pub fn SetSelection(&mut self, Handles: Vec<String>) {
		self.SelectedHandles = std::sync::Arc::new(Handles);
	}
}

use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::SurfaceTreeViewStateDTO;
