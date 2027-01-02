//! # LibraryMountain::Environment::Interface::WebviewProvider::Runtime::ResumeScript: content-script event evaluated when a panel becomes visible again

/// Content-script event evaluated when a panel becomes visible again.
pub(crate) fn Fn() -> &'static str {
	Script!("Environment/Interface/WebviewProvider/Runtime/ResumeScript")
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
