//! # LibraryMountain::Environment::Runtime::TestProvider::Methods::Test::TestingSideCarFor: leaf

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
use super::super::super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};
use crate::{RunTime::ApplicationRunTime::Struct as ApplicationRunTime, dev_log};
impl MountainEnvironment {
/// Resolves the sidecar that owns the controller/run named by a testing
	/// callback payload, falling back to `cocoon-main`.
	pub(in crate::Environment::Runtime::TestProvider) fn TestingSideCarFor(&self, Method:&str, Parameters:&Value) -> String {
		let State = &self.ApplicationState.Feature.MainThread.Testing;

		let ControllerID = match Method {
			"publishTestResults" => {
				Parameters
					.get(0)
					.and_then(|Serialized| {
						Serialized
							.get("request")
							.and_then(|Request| Request.get("targets"))
							.and_then(Value::as_array)
							.and_then(|Targets| Targets.first())
							.and_then(|Target| Target.get("controllerId"))
							.or_else(|| Serialized.get("controllerId"))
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
						Run.get("controllerId")
							.and_then(Value::as_str)
							.map(str::to_string)
					})
			},

			_ => None,
		};

		if let Some(ControllerID) = ControllerID {
			let StateGuard = self.ApplicationState.TestProviderState.read();

			if let Some(Controller) = StateGuard.Controllers.get(&ControllerID)
			{
				if let Some(SideCar) = Controller.SideCarIdentifier.as_deref() {
					if !SideCar.is_empty() {
						return SideCar.to_string();
					}
				}
			}
		}

		"cocoon-main".to_string()
	}
}
