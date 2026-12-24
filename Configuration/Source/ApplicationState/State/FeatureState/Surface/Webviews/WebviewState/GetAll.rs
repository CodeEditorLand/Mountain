//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::GetAll: GetAll

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct;

impl Struct {
	/// Gets all active webviews.
	pub fn GetAll(&self) -> HashMap<String, WebviewStateDTO> {
		self.ActiveWebviews.range_cloned::<String, _>(..).collect()
	}
}
