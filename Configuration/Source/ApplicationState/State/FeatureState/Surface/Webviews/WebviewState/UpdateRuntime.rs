//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::UpdateRuntime: UpdateRuntime

impl WebviewsWebviewState {
	/// Applies `Update` to the runtime entry for `ID`; answers whether the
	/// entry existed.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn UpdateRuntime(
		&self,

		ID: &str,

		Update: impl FnOnce(&mut WebviewRuntime),
	) -> bool {
		self.Runtime.update(ID, |_, Runtime| Update(Runtime)).is_some()
	}

	/// Applies `Update` to the runtime entry for `ID` through the owning
	/// reactor; answers whether the entry existed.
	///
	/// Under `ReactorSurfaceState` this is an `async fn` and the closure runs
	/// inside the actor, so it must be `Send + 'static` and must not block or
	/// await. The default mode signature is the synchronous map update.
	#[cfg(feature = "ReactorSurfaceState")]
	pub async fn UpdateRuntime(
		&self,

		ID: &str,

		Update: impl FnOnce(&mut WebviewRuntime) + Send + 'static,
	) -> bool {
		self.Webviews.UpdateRuntime(ID, Update).await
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
