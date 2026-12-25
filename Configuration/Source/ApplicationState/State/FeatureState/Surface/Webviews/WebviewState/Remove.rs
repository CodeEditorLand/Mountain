//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Remove: Remove

impl Struct {
	/// Removes a webview by its ID.
	pub fn Remove(&self, id:&str) {
		self.ActiveWebviews.remove(id);

		dev_log!("extensions", "[WebviewState] Webview removed: {}", id);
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
