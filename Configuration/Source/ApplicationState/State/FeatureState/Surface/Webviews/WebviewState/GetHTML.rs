//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::GetHTML: GetHTML

impl Struct {
	/// The last HTML stored for the webview `id`, if any.
	pub fn GetHTML(&self, id:&str) -> Option<String> {
		self.ActiveWebviews.read(id, |_, Webview| Webview.HTML.clone())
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
