//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::GetHTML: GetHTML

impl WebviewsWebviewState {
	/// The last HTML stored for the webview `id`, if any.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn GetHTML(&self, id: &str) -> Option<String> {
		self.ActiveWebviews.read(id, |_, Webview| Webview.HTML.clone())
	}

	/// The last HTML stored for the webview `id`, if any, from the latest
	/// immutable snapshot.
	#[cfg(feature = "ReactorSurfaceState")]
	pub fn GetHTML(&self, id: &str) -> Option<String> {
		self.Webviews.Read(|Tables| {
			Tables.ActiveWebviews.get(id).map(|Webview| Webview.HTML.clone())
		})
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
