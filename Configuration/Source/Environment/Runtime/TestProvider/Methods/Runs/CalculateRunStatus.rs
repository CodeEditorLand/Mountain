//! # LibraryMountain::Environment::Runtime::TestProvider::Methods::Runs::CalculateRunStatus: derives a run's final status from its stored per-test results

impl MountainEnvironment {
	/// Derives a run's final status from its stored per-test results.
	///
	/// Empty results are `Passed`; any `Errored` result wins over `Failed`;
	/// an unknown run id returns `Errored`.
	pub(crate) async fn CalculateRunStatus(
		&self,

		RunIdentifier: &str,
	) -> TestRunStatus::TestProviderTestRunStatusEnumType {
		#[cfg(not(feature = "ReactorTestProvider"))]
		let TestRunRecord = self
			.ApplicationState
			.TestProviderState
			.read()
			.ActiveRuns
			.get(RunIdentifier)
			.cloned();

		#[cfg(feature = "ReactorTestProvider")]
		let TestRunRecord = self
			.ApplicationState
			.TestProviderState
			.read()
			.Handle
			.Run(RunIdentifier);

		match TestRunRecord {
			Some(TestRunRecord) => {
				if TestRunRecord.Results.is_empty() {
					TestRunStatus::TestProviderTestRunStatusEnumType::Passed
				} else {
					let HasFailed = TestRunRecord.Results.values().any(|R| {
						R.Status == TestRunStatus::TestProviderTestRunStatusEnumType::Failed
					});

					if TestRunRecord.Results.values().any(|R| {
						R.Status == TestRunStatus::TestProviderTestRunStatusEnumType::Errored
					}) {
						TestRunStatus::TestProviderTestRunStatusEnumType::Errored
					} else if HasFailed {
						TestRunStatus::TestProviderTestRunStatusEnumType::Failed
					} else {
						TestRunStatus::TestProviderTestRunStatusEnumType::Passed
					}
				}
			},

			None => TestRunStatus::TestProviderTestRunStatusEnumType::Errored,
		}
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
	TestRunStatus,
};
use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
