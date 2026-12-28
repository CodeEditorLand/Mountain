//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::Update: Update

impl Struct {

	/// Applies `Update` to the tree view under `<id>` through the owning
	/// reactor; answers whether the view existed.
	///
	/// Mirrors `BBTreeMap::update`: the closure runs only on an existing entry
	/// and a new snapshot is published only when the entry existed. The
	/// closure runs inside the reactor, so it observes the latest state and
	/// its mutation is published atomically.
	pub async fn Update(
		&self,

		id:&str,

		update:impl FnOnce(&str, &mut TreeViewStateDTO) + Send + 'static,
	) -> bool {
		self.ActiveTreeViews.Update(id, update).await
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
