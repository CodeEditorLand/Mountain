//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::SetTitle: SetTitle

impl Struct {

	/// Updates the title of the active webview `id` through the owning reactor.
	///
	/// Mirrors `BBTreeMap::update`: an absent id is a no-op and a new snapshot
	/// is published only when the entry existed.
	pub async fn SetTitle(&self, id:&str, title:String) {
		self.Webviews.SetTitle(id, title).await;
	}
}

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use serde_json::Value;

use crate::{
	ApplicationState::{
		DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO,
		State::FeatureState::Surface::Webviews::WebviewState::Struct,
	},
	dev_log,
};
