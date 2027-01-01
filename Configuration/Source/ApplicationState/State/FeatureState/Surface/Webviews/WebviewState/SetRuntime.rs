//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::SetRuntime: SetRuntime

impl WebviewsWebviewState {
	/// Stores the runtime entry for `ID`.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn SetRuntime(&self, ID: String, Runtime: WebviewRuntime) {
		let _ = self.Runtime.insert(ID, Runtime);
	}

	/// Stores the runtime entry for `ID` through the owning reactor.
	///
	/// Under `ReactorSurfaceState` this is an `async fn`; the default mode
	/// signature is the synchronous map insert.
	#[cfg(feature = "ReactorSurfaceState")]
	pub async fn SetRuntime(&self, ID: String, Runtime: WebviewRuntime) {
		self.Webviews.SetRuntime(ID, Runtime).await;
	}
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	ApplicationState::{
		DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO as WebviewStateDTO,
		State::FeatureState::Surface::Webviews::{
			WebviewRuntime::WebviewsWebviewRuntime as WebviewRuntime,
			WebviewState::WebviewsWebviewState,
		},
	},
	dev_log,
};
