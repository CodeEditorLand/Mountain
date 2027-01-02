//! # LibraryMountain::Environment::Runtime::TestProvider::Methods::Runs::StoreTestResults: inserts per-test results into an active run, keyed by test identifier

impl MountainEnvironment {
	/// Inserts per-test results into an active run, keyed by test identifier.
	///
	/// # Errors
	///
	/// Returns `TestRunNotFound` for an unknown run id.
	pub(crate) async fn StoreTestResults(
		&self,

		RunIdentifier: &str,

		Results: Vec<TestResult::TestProviderTestResultRowType>,
	) -> Result<(), Error_Common::ErrorCommon> {
		#[cfg(not(feature = "ReactorTestProvider"))]
		let Outcome = {
			let mut StateGuard =
				self.ApplicationState.TestProviderState.write();

			match StateGuard.ActiveRuns.get_mut(RunIdentifier) {
				Some(TestRunRecord) => {
					for Result in Results {
						TestRunRecord
							.Results
							.insert(Result.TestIdentifier.clone(), Result);
					}

					Ok(())
				},

				None => {
					Err(Error_Common::ErrorCommon::TestRunNotFound {
						RunIdentifier: RunIdentifier.to_string(),
					})
				},
			}
		};

		#[cfg(feature = "ReactorTestProvider")]
		let Outcome = {
			let ProviderState =
				self.ApplicationState.TestProviderState.read().Handle.clone();

			if ProviderState.StoreTestResults(RunIdentifier, Results).await {
				Ok(())
			} else {
				Err(Error_Common::ErrorCommon::TestRunNotFound {
					RunIdentifier: RunIdentifier.to_string(),
				})
			}
		};

		Outcome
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

use super::super::super::super::{
	super::super::MountainEnvironment::{
		MountainEnvironment,
		SubscriptionProvider,
	},
	TestResult,
};
use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
