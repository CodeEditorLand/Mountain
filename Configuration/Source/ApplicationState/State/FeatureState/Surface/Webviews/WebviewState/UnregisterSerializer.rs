//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::UnregisterSerializer: UnregisterSerializer

impl WebviewsWebviewState {

	/// Removes and returns the panel serializer registered for `ViewType`.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn UnregisterSerializer(
		&self,

		ViewType:&str,
	) -> Option<WebviewProviderRegistration> {
		let Removed = self.Serializers.remove(ViewType);

		let _ = self
			.Registrations
			.Release_Webview(&format!("serializer:{ViewType}"));

		if Removed.is_some() {
			dev_log!(
				"extensions",

				"[WebviewState] Panel serializer removed: {}",

				ViewType
			);
		}

		Removed
	}

	/// Removes and returns the panel serializer registered for `ViewType`
	/// through the owning reactor.
	///
	/// Under `ReactorSurfaceState` this is an `async fn`; the default mode
	/// signature is the synchronous map removal.
	#[cfg(feature = "ReactorSurfaceState")]
	pub async fn UnregisterSerializer(
		&self,

		ViewType:&str,
	) -> Option<WebviewProviderRegistration> {
		let Removed = self.Webviews.UnregisterSerializer(ViewType).await;

		let _ = self
			.Registrations
			.Release_Webview(&format!("serializer:{ViewType}"));

		if Removed.is_some() {
			dev_log!(
				"extensions",

				"[WebviewState] Panel serializer removed: {}",

				ViewType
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
