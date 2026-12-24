//! # LibraryMountain::Environment::Interface::WebviewProvider::Runtime::NowMilliseconds: fn

use serde_json::{Value, json};
use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::State::FeatureState::Surface::Webviews::WebviewRuntime::Struct as WebviewRuntime,
	ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct as WebviewState,
	dev_log,
};

/// Current wall-clock time in unix milliseconds, saturating at 0.
pub(in crate::Environment::Interface::WebviewProvider) fn Fn() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
}
