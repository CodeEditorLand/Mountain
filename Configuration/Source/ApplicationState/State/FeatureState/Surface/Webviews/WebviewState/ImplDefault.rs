//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::ImplDefault: ImplDefault

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct;

impl Default for Struct {
	fn default() -> Self {
		dev_log!(
			"extensions",
			"[WebviewState] Initializing default webview state..."
		);

		Self {
			ActiveWebviews:Arc::new(BBTreeMap::new()),

			Serializers:Arc::new(BBTreeMap::new()),

			ViewProviders:Arc::new(BBTreeMap::new()),

			Runtime:Arc::new(BBTreeMap::new()),
		}
	}
}
