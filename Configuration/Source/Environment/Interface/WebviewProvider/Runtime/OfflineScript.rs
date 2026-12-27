//! # LibraryMountain::Environment::Interface::WebviewProvider::Runtime::OfflineScript: fn

/// Content-script event evaluated when offline mode changes.
pub(crate) fn Fn(Offline:bool) -> String {
	crate::Script::Bind(
		Script!("Environment/Interface/WebviewProvider/Runtime/OfflineScript"),
		&json!({ "__LAND_OFFLINE__": Offline }),
	)
	.unwrap_or_else(|Error| {
		dev_log!("lifecycle", "warn: offline script: {}", Error);

		String::new()
	})
}

use serde_json::{Value, json};

use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::State::FeatureState::Surface::Webviews::{
		WebviewRuntime::Struct as WebviewRuntime,
		WebviewState::Struct as WebviewState,
	},
	dev_log,
};
