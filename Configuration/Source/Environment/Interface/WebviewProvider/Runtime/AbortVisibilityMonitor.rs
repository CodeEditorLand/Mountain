//! # LibraryMountain::Environment::Interface::WebviewProvider::Runtime::AbortVisibilityMonitor: fn

use serde_json::{Value, json};
use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::State::FeatureState::Surface::Webviews::WebviewRuntime::Struct as WebviewRuntime,
	ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct as WebviewState,
	dev_log,
};

/// Aborts the visibility monitor task for `Handle`, if one is running.
pub(in crate::Environment::Interface::WebviewProvider) fn Fn(env:&MountainEnvironment, Handle:&str) {
	if let Some(Runtime) =
		env.ApplicationState.Feature.Webviews.GetRuntime(Handle)
	{
		if let Some(Monitor) = Runtime.Monitor {
			Monitor.abort();
		}
	}
}
