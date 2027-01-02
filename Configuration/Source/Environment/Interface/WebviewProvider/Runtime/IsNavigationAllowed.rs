//! # LibraryMountain::Environment::Interface::WebviewProvider::Runtime::IsNavigationAllowed: returns whether `URL` may navigate the panel `Handle`; delegates to `Common::URI::Scheme::Origin::NavigationAllowed`

/// Returns whether `URL` may navigate the panel `Handle`; delegates to
/// `Common::URI::Scheme::Origin::NavigationAllowed` with the panel's registered
/// custom protocols.
pub(crate) fn Fn(
	Webviews: &WebviewState,

	Handle: &str,

	URL: &url::Url,
) -> bool {
	let CustomProtocols = Webviews
		.GetRuntime(Handle)
		.map(|Runtime| Runtime.CustomProtocols)
		.unwrap_or_default();

	Common::URI::Scheme::Origin::NavigationAllowed(
		URL.scheme(),
		URL.host_str(),
		&CustomProtocols,
	)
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
