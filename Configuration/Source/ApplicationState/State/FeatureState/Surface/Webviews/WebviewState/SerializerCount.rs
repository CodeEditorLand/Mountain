//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::SerializerCount: SerializerCount

impl WebviewsWebviewState {

	/// Returns how many panel serializers are registered.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn SerializerCount(&self) -> usize {
		self.Serializers.range_cloned::<String, _>(..).count()
	}

	/// Returns how many panel serializers are registered in the latest
	/// immutable snapshot.
	#[cfg(feature = "ReactorSurfaceState")]
	pub fn SerializerCount(&self) -> usize {
		self.Webviews.Read(|Tables| Tables.Serializers.len())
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
