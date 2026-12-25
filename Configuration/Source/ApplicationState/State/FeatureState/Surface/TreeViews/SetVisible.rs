//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::SetVisible: SetVisible

impl Struct {
	/// Updates the visibility state for a tree view by ID.
	///
	/// Does nothing when `<id>` is not registered: `BBTreeMap::update` runs the
	/// closure only on an existing entry.
	pub fn SetVisible(&self, id:&str, visible:bool) {
		self.ActiveTreeViews.update(id, |_, entry| {
			entry.IsVisible = visible;
		});

		dev_log!(
			"extensions",
			"[TreeViewState] visibility id={} visible={}",
			id,
			visible
		);
	}
}

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Surface::TreeViewStateDTO::Struct as TreeViewStateDTO,
		State::FeatureState::Surface::TreeViews::Struct,
	},
	dev_log,
};
