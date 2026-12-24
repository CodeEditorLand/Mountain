//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::AddOrUpdate: AddOrUpdate

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct;

impl Struct {
	/// Adds or updates a webview.
	pub fn AddOrUpdate(&self, id:String, webview:WebviewStateDTO) {
		let _ = self.ActiveWebviews.insert(id, webview);

		dev_log!("extensions", "[WebviewState] Webview added/updated");
	}
}
