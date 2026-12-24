//! # LibraryMountain::Environment::Interface::WebviewProvider::Runtime::EnsureRuntime: fn

use serde_json::{Value, json};
use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::State::FeatureState::Surface::Webviews::WebviewRuntime::Struct as WebviewRuntime,
	ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct as WebviewState,
	dev_log,
};
use super::NowMilliseconds;

/// Creates the default runtime entry for a newly created panel.
pub(in crate::Environment::Interface::WebviewProvider) fn Fn(env:&MountainEnvironment, Handle:&str) {
	if env.ApplicationState.Feature.Webviews.GetRuntime(Handle).is_some() {
		return;
	}

	let mut Runtime =
		WebviewRuntime { Handle:Handle.to_string(), ..Default::default() };

	Runtime.Performance.CreatedAtMs = NowMilliseconds::Fn();

	env.ApplicationState
		.Feature
		.Webviews
		.SetRuntime(Handle.to_string(), Runtime);
}
