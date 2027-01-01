//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::GetRuntime: GetRuntime

impl WebviewsWebviewState {
	/// Returns the runtime entry for `ID`.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn GetRuntime(&self, ID: &str) -> Option<WebviewRuntime> {
		self.Runtime.read(ID, |_, Runtime| Runtime.clone())
	}

	/// Returns the runtime entry for `ID` from the latest immutable snapshot.
	#[cfg(feature = "ReactorSurfaceState")]
	pub fn GetRuntime(&self, ID: &str) -> Option<WebviewRuntime> {
		self.Webviews.Read(|Tables| {
			Tables.Runtime.get(ID).map(|Runtime| (**Runtime).clone())
		})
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
