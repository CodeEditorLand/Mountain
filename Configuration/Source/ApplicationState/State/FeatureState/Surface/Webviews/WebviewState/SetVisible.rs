//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::SetVisible: SetVisible

impl WebviewsWebviewState {
	/// Sets the visibility flag of the active webview `id` through the owning
	/// reactor.
	///
	/// Mirrors `BBTreeMap::update`: an absent id is a no-op and a new snapshot
	/// is published only when the entry existed.
	pub async fn SetVisible(&self, id: &str, visible: bool) {
		self.Webviews.SetVisible(id, visible).await;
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
