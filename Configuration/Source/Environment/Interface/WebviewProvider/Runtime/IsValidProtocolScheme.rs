//! # LibraryMountain::Environment::Interface::WebviewProvider::Runtime::IsValidProtocolScheme: returns whether `Scheme` is a valid, non-reserved custom protocol scheme; delegates to `Common::URI::Scheme::Webview::IsValidCustomProtocol`

/// Returns whether `Scheme` is a valid, non-reserved custom protocol scheme;
/// delegates to `Common::URI::Scheme::Webview::IsValidCustomProtocol`.
pub(crate) fn Fn(Scheme: &str) -> bool {
	Common::URI::Scheme::Webview::IsValidCustomProtocol(Scheme)
}

use serde_json::{Value, json};

use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::State::FeatureState::Surface::Webviews::{
		WebviewRuntime::WebviewsWebviewRuntime as WebviewRuntime,
		WebviewState::WebviewsWebviewState as WebviewState,
	},
	dev_log,
};
