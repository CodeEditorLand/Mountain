//! # LibraryMountain::Environment::Runtime::TestProvider::Helpers::ControllerKnown: whether `ControllerID` is registered through either controller registry

/// Whether `ControllerID` is registered through either controller registry.
pub(crate) fn Fn(
	Environment: &MountainEnvironment,

	ControllerID: &str,
) -> bool {
	if Environment
		.ApplicationState
		.Feature
		.MainThread
		.Testing
		.Controllers
		.Contains(ControllerID)
	{
		return true;
	}

	let StateGuard = Environment.ApplicationState.TestProviderState.read();

	#[cfg(not(feature = "ReactorTestProvider"))]
	let Known = StateGuard.Controllers.contains_key(ControllerID);

	#[cfg(feature = "ReactorTestProvider")]
	let Known = StateGuard.Handle.ContainsController(ControllerID);

	Known
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _, SkyEvent},
	Testing,
	Testing::QualityTesting as _,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};

use crate::{
	Environment::MountainEnvironment::{
		MountainEnvironment,
		SubscriptionProvider,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
