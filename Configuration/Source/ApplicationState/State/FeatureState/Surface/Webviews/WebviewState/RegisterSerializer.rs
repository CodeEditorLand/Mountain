//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::RegisterSerializer: RegisterSerializer

impl WebviewsWebviewState {

	/// Stores the panel serializer registered for `ViewType`.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn RegisterSerializer(
		&self,

		ViewType:String,

		Registration:WebviewProviderRegistration,
	) {
		if let Err(Refusal) = self.Registrations.Replace_Webview(
			&format!("serializer:{ViewType}"),

			&Registration.Sidecar,
		) {
			dev_log!(
				"extensions",

				"[WebviewState] Panel serializer registration refused: {}",

				Refusal.Message
			);

			return;
		}

		let _ = self.Serializers.insert(ViewType, Registration);

		dev_log!("extensions", "[WebviewState] Panel serializer registered");
	}

	/// Stores the panel serializer registered for `ViewType` through the owning
	/// reactor.
	///
	/// Under `ReactorSurfaceState` this is an `async fn`; the default mode
	/// signature is the synchronous map insert.
	#[cfg(feature = "ReactorSurfaceState")]
	pub async fn RegisterSerializer(
		&self,

		ViewType:String,

		Registration:WebviewProviderRegistration,
	) {
		if let Err(Refusal) = self.Registrations.Replace_Webview(
			&format!("serializer:{ViewType}"),

			&Registration.Sidecar,
		) {
			dev_log!(
				"extensions",

				"[WebviewState] Panel serializer registration refused: {}",

				Refusal.Message
			);

			return;
		}

		self.Webviews.RegisterSerializer(ViewType, Registration).await;

		dev_log!("extensions", "[WebviewState] Panel serializer registered");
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
