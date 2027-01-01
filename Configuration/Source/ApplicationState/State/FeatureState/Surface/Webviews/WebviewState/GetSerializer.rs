//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::GetSerializer: GetSerializer

impl WebviewsWebviewState {
	/// Returns the panel serializer registered for `ViewType`.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn GetSerializer(
		&self,

		ViewType: &str,
	) -> Option<WebviewProviderRegistration> {
		self.Serializers.read(ViewType, |_, Registration| Registration.clone())
	}

	/// Returns the panel serializer registered for `ViewType` from the latest
	/// immutable snapshot.
	#[cfg(feature = "ReactorSurfaceState")]
	pub fn GetSerializer(
		&self,

		ViewType: &str,
	) -> Option<WebviewProviderRegistration> {
		self.Webviews.Read(|Tables| {
			Tables
				.Serializers
				.get(ViewType)
				.map(|Registration| (**Registration).clone())
		})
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
