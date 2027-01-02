//! # LibraryMountain::Environment::Runtime::TestProvider::Methods::Test::SendTestingNotification: sends one fire-and-forget `ExtHostTesting$<Method>` notification to the extension host

impl MountainEnvironment {
	/// Sends one fire-and-forget `ExtHostTesting$<Method>` notification to the
	/// extension host, returning whether the frame was accepted by the
	/// transport; failures are logged at warn level and swallowed.
	pub(crate) async fn SendTestingNotification(
		&self,

		Method: &str,

		Parameters: Value,
	) -> bool {
		let IPCProvider: Arc<dyn Common::IPC::Provider::IPCProviderTrait> =
			self.Require();

		let SideCar = self.TestingSideCarFor(Method, &Parameters);

		let Sent = match Method {
			"publishTestResults" => {
				IPCProvider
					.SendNotificationToSideCar(
						SideCar.clone(),
						"ExtHostTesting$publishTestResults".to_string(),
						Parameters,
					)
					.await
					.is_ok()
			},

			"disposeRun" => {
				IPCProvider
					.SendNotificationToSideCar(
						SideCar.clone(),
						"ExtHostTesting$disposeRun".to_string(),
						Parameters,
					)
					.await
					.is_ok()
			},

			"setDefaultRunProfiles" => {
				IPCProvider
					.SendNotificationToSideCar(
						SideCar.clone(),
						"ExtHostTesting$setDefaultRunProfiles".to_string(),
						Parameters,
					)
					.await
					.is_ok()
			},

			"acceptDiff" => {
				IPCProvider
					.SendNotificationToSideCar(
						SideCar.clone(),
						"ExtHostTesting$acceptDiff".to_string(),
						Parameters,
					)
					.await
					.is_ok()
			},

			"cancelExtensionTestRun" => {
				IPCProvider
					.SendNotificationToSideCar(
						SideCar.clone(),
						"ExtHostTesting$cancelExtensionTestRun".to_string(),
						Parameters,
					)
					.await
					.is_ok()
			},

			Other => {
				dev_log!(
					"extensions",
					"warn: [TestProvider] unknown ExtHostTesting callback '{}'",
					Other
				);

				false
			},
		};

		if !Sent {
			dev_log!(
				"extensions",
				"warn: [TestProvider] ExtHostTesting callback '{}' failed to send",
				Method
			);
		}

		Sent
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
