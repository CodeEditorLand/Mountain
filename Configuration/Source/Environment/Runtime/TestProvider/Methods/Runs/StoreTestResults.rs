//! # LibraryMountain::Environment::Runtime::TestProvider::Methods::Runs::StoreTestResults: leaf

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

use super::super::super::super::TestResult;
impl MountainEnvironment {
/// Inserts per-test results into an active run, keyed by test identifier.
	///
	/// # Errors
	///
	/// Returns `TestRunNotFound` for an unknown run id.
	pub(in crate::Environment::Runtime::TestProvider) async fn StoreTestResults(
		&self,

		RunIdentifier:&str,

		Results:Vec<TestResult::Struct>,
	) -> Result<(), Error_Common::Enum> {
		let mut StateGuard = self.ApplicationState.TestProviderState.write();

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
				Err(Error_Common::Enum::TestRunNotFound {
					RunIdentifier:RunIdentifier.to_string(),
				})
			},
		}
	}
}
