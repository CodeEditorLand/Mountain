//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Contains: Contains

impl WebviewsWebviewState {
	/// Checks if a webview exists.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn Contains(&self, id: &str) -> bool {
		self.ActiveWebviews.contains_key(id)
	}

	/// Checks if a webview exists in the latest immutable snapshot.
	#[cfg(feature = "ReactorSurfaceState")]
	pub fn Contains(&self, id: &str) -> bool {
		self.Webviews.Read(|Tables| Tables.ActiveWebviews.contains_key(id))
	}
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	ApplicationState::{
		DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO as WebviewStateDTO,
		State::FeatureState::Surface::Webviews::WebviewState::WebviewsWebviewState,
	},
	dev_log,
};
