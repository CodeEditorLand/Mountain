//! # LibraryMountain::Environment::Runtime::TestProvider::Helpers::ControllerKnown: leaf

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
use crate::Environment::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};
use crate::{RunTime::ApplicationRunTime::Struct as ApplicationRunTime, dev_log};
/// Whether `ControllerID` is registered through either controller registry.
pub(in crate::Environment::Runtime::TestProvider) fn Fn(
	Environment:&MountainEnvironment,

	ControllerID:&str,
) -> bool {
	let MainThreadKnown = Environment
		.ApplicationState
		.Feature
		.MainThread
		.Testing
		.Controllers
		.Contains(ControllerID);

	let ProviderKnown = {
		let StateGuard = Environment.ApplicationState.TestProviderState.read();

		StateGuard.Controllers.contains_key(ControllerID)
	};

	MainThreadKnown || ProviderKnown
}
