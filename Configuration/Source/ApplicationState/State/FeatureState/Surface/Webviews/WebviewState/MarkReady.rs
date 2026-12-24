//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::MarkReady: MarkReady

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct;

impl Struct {
	/// Marks the webview `id` ready; answers whether the id was present.
	pub fn MarkReady(&self, id:&str) -> bool {
		self.ActiveWebviews
			.update(id, |_, Webview| {
				Webview.MarkReady();
			})
			.is_some()
	}
}
