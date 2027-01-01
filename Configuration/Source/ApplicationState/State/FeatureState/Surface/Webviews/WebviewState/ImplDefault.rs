//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::ImplDefault: ImplDefault

#[cfg(not(feature = "ReactorSurfaceState"))]
impl Default for WebviewsWebviewState {

	fn default() -> Self {
		dev_log!(
			"extensions",

			"[WebviewState] Initializing default webview state..."
		);

		Self {
			ActiveWebviews:Arc::new(BBTreeMap::new()),

			Serializers:Arc::new(BBTreeMap::new()),

			ViewProviders:Arc::new(BBTreeMap::new()),

			Runtime:Arc::new(BBTreeMap::new()),

			Registrations:Common::Generated::ProviderRegistration::Provider_Registration::New(),
		}
	}
}

/// `ReactorSurfaceState` mode: the handle starts with empty snapshots and
/// spawns nothing, so `default()` stays valid outside a Tokio runtime; the
/// actor starts lazily on the first async write.
#[cfg(feature = "ReactorSurfaceState")]
impl Default for WebviewsWebviewState {

	fn default() -> Self {
		dev_log!(
			"extensions",

			"[WebviewState] Initializing default webview state..."
		);

		Self {
			Webviews:super::Reactor::Handle::Handle::new(),

			Registrations:Common::Generated::ProviderRegistration::Provider_Registration::New(),
		}
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use serde_json::Value;

use crate::{
	ApplicationState::{
		DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO as WebviewStateDTO,
		State::FeatureState::Surface::Webviews::WebviewState::WebviewsWebviewState,
	},
	dev_log,
};
