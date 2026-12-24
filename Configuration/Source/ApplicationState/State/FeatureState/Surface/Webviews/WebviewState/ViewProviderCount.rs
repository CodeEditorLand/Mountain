//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::ViewProviderCount: ViewProviderCount

impl Struct {
	/// Returns how many view providers are registered.
	pub fn ViewProviderCount(&self) -> usize {
		self.ViewProviders.range_cloned::<String, _>(..).count()
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct;
