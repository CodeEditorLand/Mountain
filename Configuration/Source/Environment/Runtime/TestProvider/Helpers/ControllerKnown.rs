//! # LibraryMountain::Environment::Runtime::TestProvider::Helpers::ControllerKnown: leaf

/// Whether `ControllerID` is registered through either controller registry.
pub(crate) fn Fn(Environment:&MountainEnvironment, ControllerID:&str) -> bool {
	Environment
		.ApplicationState
		.Feature
		.MainThread
		.Testing
		.Controllers
		.Contains(ControllerID)
		|| ({
			let StateGuard =
				Environment.ApplicationState.TestProviderState.read();

			StateGuard.Controllers.contains_key(ControllerID)
		})
}

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC::{DTO::Target, Provider::Trait as _, SkyEvent},
	Testing,
	Testing::Trait as _,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};

use crate::{
	Environment::MountainEnvironment::{
		MountainEnvironment,
		SubscriptionProvider,
	},
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
