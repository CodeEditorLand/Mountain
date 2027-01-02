//! # LibraryMountain::Environment::Runtime::TestProvider::Methods::Test::TestingSideCarFor: resolves the sidecar that owns the controller/run named by a testing callback payload, falling back to `cocoon-main`

impl MountainEnvironment {
	/// Resolves the sidecar that owns the controller/run named by a testing
	/// callback payload, falling back to `cocoon-main`.
	pub(crate) fn TestingSideCarFor(
		&self,

		Method: &str,

		Parameters: &Value,
	) -> String {
		let State = &self.ApplicationState.Feature.MainThread.Testing;

		if let Some(ControllerID) = match Method {
			"publishTestResults" => {
				Parameters
					.get(0)
					.and_then(|Serialized| {
						Serialized
							.get("request")
							.and_then(|Request| Request.get("targets"))
							.and_then(Value::as_array)
							.and_then(|Targets| Targets.first())
							.and_then(|Target| Target.get("controllerID"))
							.or_else(|| Serialized.get("controllerID"))
					})
					.and_then(Value::as_str)
					.map(str::to_string)
			},

			"disposeRun" | "cancelExtensionTestRun" => {
				Parameters
					.get(0)
					.and_then(Value::as_str)
					.and_then(|RunID| State.Runs.Get(RunID))
					.and_then(|Run| {
						Run.get("controllerID")
							.and_then(Value::as_str)
							.map(str::to_string)
					})
			},

			_ => None,
		} {
			#[cfg(not(feature = "ReactorTestProvider"))]
			let SideCar = self
				.ApplicationState
				.TestProviderState
				.read()
				.Controllers
				.get(&ControllerID)
				.and_then(|Controller| Controller.SideCarIdentifier.clone());

			#[cfg(feature = "ReactorTestProvider")]
			let SideCar = self
				.ApplicationState
				.TestProviderState
				.read()
				.Handle
				.Controller(&ControllerID)
				.and_then(|Controller| Controller.SideCarIdentifier);

			if let Some(SideCar) = SideCar {
				if !SideCar.is_empty() {
					return SideCar;
				}
			}
		}

		"cocoon-main".to_string()
	}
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

use super::super::super::super::super::MountainEnvironment::{
	MountainEnvironment,
	SubscriptionProvider,
};
use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
