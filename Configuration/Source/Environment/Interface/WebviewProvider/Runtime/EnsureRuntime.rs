//! # LibraryMountain::Environment::Interface::WebviewProvider::Runtime::EnsureRuntime: creates the default runtime entry for a newly created panel

/// Creates the default runtime entry for a newly created panel.
#[cfg(not(feature = "ReactorSurfaceState"))]
pub(crate) fn Fn(env: &MountainEnvironment, Handle: &str) {
	if env.ApplicationState.Feature.Webviews.GetRuntime(Handle).is_some() {
		return;
	}

	let mut Runtime =
		WebviewRuntime { Handle: Handle.to_string(), ..Default::default() };

	Runtime.Performance.CreatedAtMs = Hosted::Time::Now_Millis::Fn();

	env.ApplicationState
		.Feature
		.Webviews
		.SetRuntime(Handle.to_string(), Runtime);
}

/// Creates the default runtime entry for a newly created panel through the
/// owning reactor.
#[cfg(feature = "ReactorSurfaceState")]
pub(crate) async fn Fn(env: &MountainEnvironment, Handle: &str) {
	if env.ApplicationState.Feature.Webviews.GetRuntime(Handle).is_some() {
		return;
	}

	let mut Runtime =
		WebviewRuntime { Handle: Handle.to_string(), ..Default::default() };

	Runtime.Performance.CreatedAtMs = Hosted::Time::Now_Millis::Fn();

	env.ApplicationState
		.Feature
		.Webviews
		.SetRuntime(Handle.to_string(), Runtime)
		.await;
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
