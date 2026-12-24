//! # LibraryMountain::Environment::Interface::WebviewProvider::Runtime::PauseScript: fn

use serde_json::{Value, json};
use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::State::FeatureState::Surface::Webviews::WebviewRuntime::Struct as WebviewRuntime,
	ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct as WebviewState,
	dev_log,
};

/// Content-script event evaluated when a hidden panel is paused.
pub(in crate::Environment::Interface::WebviewProvider) fn Fn() -> &'static str {
	"window.__LAND_WEBVIEW_PAUSED__ = true; window.dispatchEvent(new \
	 CustomEvent('land:webview-pause')); true"
}
