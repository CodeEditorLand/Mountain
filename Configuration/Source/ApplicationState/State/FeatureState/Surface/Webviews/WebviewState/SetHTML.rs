//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::SetHTML: SetHTML

impl Struct {
	/// Stores the webview `id`'s last HTML content; answers whether the id
	/// was present.
	pub fn SetHTML(&self, id:&str, HTML:String) -> bool {
		self.ActiveWebviews
			.update(id, |_, Webview| {
				Webview.UpdateHTML(HTML.clone());
			})
			.is_some()
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct;
