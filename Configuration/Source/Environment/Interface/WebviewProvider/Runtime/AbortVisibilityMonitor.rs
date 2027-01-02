//! # LibraryMountain::Environment::Interface::WebviewProvider::Runtime::AbortVisibilityMonitor: aborts the visibility monitor task for `Handle`, if one is running

/// Aborts the visibility monitor task for `Handle`, if one is running.
pub(crate) fn Fn(env: &MountainEnvironment, Handle: &str) {
	if let Some(Runtime) =
		env.ApplicationState.Feature.Webviews.GetRuntime(Handle)
	{
		if let Some(Monitor) = Runtime.Monitor {
			Monitor.abort();
		}
	}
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
