//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::GetHTML: GetHTML

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct;

impl Struct {
	/// The last HTML stored for the webview `id`, if any.
	pub fn GetHTML(&self, id:&str) -> Option<String> {
		self.ActiveWebviews.read(id, |_, Webview| Webview.HTML.clone())
	}
}
