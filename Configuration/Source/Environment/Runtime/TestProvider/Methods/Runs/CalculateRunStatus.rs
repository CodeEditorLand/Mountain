//! # LibraryMountain::Environment::Runtime::TestProvider::Methods::Runs::CalculateRunStatus: leaf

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
use super::super::super::super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};
use crate::{RunTime::ApplicationRunTime::Struct as ApplicationRunTime, dev_log};

use super::super::super::super::TestRunStatus;
impl MountainEnvironment {
/// Derives a run's final status from its stored per-test results.
	///
	/// Empty results are `Passed`; any `Errored` result wins over `Failed`;
	/// an unknown run id returns `Errored`.
	pub(in crate::Environment::Runtime::TestProvider) async fn CalculateRunStatus(
		&self,

		RunIdentifier:&str,
	) -> TestRunStatus::Enum {
		let StateGuard = self.ApplicationState.TestProviderState.read();

		match StateGuard.ActiveRuns.get(RunIdentifier) {
			Some(TestRunRecord) => {
				if TestRunRecord.Results.is_empty() {
					TestRunStatus::Enum::Passed
				} else {
					let HasFailed = TestRunRecord
						.Results
						.values()
						.any(|R| R.Status == TestRunStatus::Enum::Failed);

					if TestRunRecord
						.Results
						.values()
						.any(|R| R.Status == TestRunStatus::Enum::Errored)
					{
						TestRunStatus::Enum::Errored
					} else if HasFailed {
						TestRunStatus::Enum::Failed
					} else {
						TestRunStatus::Enum::Passed
					}
				}
			},

			None => TestRunStatus::Enum::Errored,
		}
	}
}
