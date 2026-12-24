//! # LibraryMountain::Environment::Interface::WebviewProvider::Runtime::OfflineScript: fn

use serde_json::{Value, json};
use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::State::FeatureState::Surface::Webviews::WebviewRuntime::Struct as WebviewRuntime,
	ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct as WebviewState,
	dev_log,
};

/// Content-script event evaluated when offline mode changes.
pub(in crate::Environment::Interface::WebviewProvider) fn Fn(Offline:bool) -> String {
	format!(
		"window.__LAND_WEBVIEW_OFFLINE__ = {}; window.dispatchEvent(new \
		 CustomEvent('land:webview-offline', {{ detail: {{ offline: {} }} }})); \
		 true",
		Offline, Offline
	)
}
