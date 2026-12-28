//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::SetVisible: SetVisible

impl Struct {

	/// Updates the visibility state for a tree view by ID.
	///
	/// Does nothing when `<id>` is not registered: `BBTreeMap::update` runs the
	/// closure only on an existing entry.
	#[cfg(not(feature = "ReactorSurfaceState"))]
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

	/// Updates the visibility state for a tree view by ID through the owning
	/// reactor.
	///
	/// Does nothing when `<id>` is not registered. Under `ReactorSurfaceState`
	/// this is an `async fn` that awaits the typed `SetVisible` command's
	/// reply; the default mode signature is the synchronous map update.
	#[cfg(feature = "ReactorSurfaceState")]
	pub async fn SetVisible(&self, id:&str, visible:bool) {
		self.ActiveTreeViews.SetVisible(id, visible).await;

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
