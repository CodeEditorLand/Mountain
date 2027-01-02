//! # LibraryMountain::Environment::Interface::WebviewProvider::Runtime::PauseScript: content-script event evaluated when a hidden panel is paused

/// Content-script event evaluated when a hidden panel is paused.
pub(crate) fn Fn() -> &'static str {
	Script!("Environment/Interface/WebviewProvider/Runtime/PauseScript")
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
