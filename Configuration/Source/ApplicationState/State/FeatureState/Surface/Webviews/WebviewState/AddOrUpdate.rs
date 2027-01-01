//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::AddOrUpdate: AddOrUpdate

impl WebviewsWebviewState {
	/// Adds or updates a webview.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn AddOrUpdate(&self, id: String, webview: WebviewStateDTO) {
		let _ = self.ActiveWebviews.insert(id, webview);

		dev_log!("extensions", "[WebviewState] Webview added/updated");
	}

	/// Adds or updates a webview through the owning reactor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorSurfaceState` this is an `async fn` that awaits the typed
	/// `AddOrUpdate` command's reply after the new snapshot is published. The
	/// default mode signature is the synchronous map insert.
	#[cfg(feature = "ReactorSurfaceState")]
	pub async fn AddOrUpdate(&self, id: String, webview: WebviewStateDTO) {
		self.Webviews.AddOrUpdate(id, webview).await;

		dev_log!("extensions", "[WebviewState] Webview added/updated");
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
