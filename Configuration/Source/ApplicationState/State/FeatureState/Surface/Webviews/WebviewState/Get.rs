//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Get: Get

impl Struct {
	/// Gets a webview by its ID.
	pub fn Get(&self, id:&str) -> Option<WebviewStateDTO> {
		self.ActiveWebviews.read(id, |_, Webview| Webview.clone())
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct;
