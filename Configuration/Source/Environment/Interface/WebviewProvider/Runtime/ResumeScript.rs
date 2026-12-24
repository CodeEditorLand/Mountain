//! # LibraryMountain::Environment::Interface::WebviewProvider::Runtime::ResumeScript: fn

/// Content-script event evaluated when a panel becomes visible again.
pub(crate) fn Fn() -> &'static str {
	"window.__LAND_WEBVIEW_PAUSED__ = false; window.dispatchEvent(new \
	 CustomEvent('land:webview-resume')); true"
}

use serde_json::{Value, json};
use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::State::FeatureState::Surface::Webviews::WebviewRuntime::Struct as WebviewRuntime,
	ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct as WebviewState,
	dev_log,
};
