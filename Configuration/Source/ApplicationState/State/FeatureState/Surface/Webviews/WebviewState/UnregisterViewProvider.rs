//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::UnregisterViewProvider: UnregisterViewProvider

impl WebviewsWebviewState {

	/// Removes and returns the view provider registered for `ViewID`.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn UnregisterViewProvider(
		&self,

		ViewID:&str,
	) -> Option<WebviewProviderRegistration> {
		let Removed = self.ViewProviders.remove(ViewID);

		let _ = self.Registrations.Release_Webview(&format!("view:{ViewID}"));

		if Removed.is_some() {
			dev_log!(
				"extensions",

				"[WebviewState] View provider removed: {}",

				ViewID
			);
		}

		Removed
	}

	/// Removes and returns the view provider registered for `ViewID` through
	/// the owning reactor.
	///
	/// Under `ReactorSurfaceState` this is an `async fn`; the default mode
	/// signature is the synchronous map removal.
	#[cfg(feature = "ReactorSurfaceState")]
	pub async fn UnregisterViewProvider(
		&self,

		ViewID:&str,
	) -> Option<WebviewProviderRegistration> {
		let Removed = self.Webviews.UnregisterViewProvider(ViewID).await;

		let _ = self.Registrations.Release_Webview(&format!("view:{ViewID}"));

		if Removed.is_some() {
			dev_log!(
				"extensions",

				"[WebviewState] View provider removed: {}",

				ViewID
			);
		}

		Removed
	}
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	ApplicationState::{
		DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO as WebviewStateDTO,
		State::FeatureState::Surface::Webviews::{
			WebviewProviderRegistration::WebviewsWebviewProviderRegistration as WebviewProviderRegistration,
			WebviewState::WebviewsWebviewState,
		},
	},
	dev_log,
};
