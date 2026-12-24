//! # LibraryMountain::Environment::Runtime::TestProvider::Methods::Runs::StoreMainThreadResults: leaf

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

use super::super::super::super::Helpers::TestRunStatusNumber::Fn as TestRunStatusNumber;
use super::super::super::super::TestResult;
impl MountainEnvironment {
/// Merges parsed provider results into the shared MainThread testing run so
	/// the stored results and the run status reflect error envelopes as well as
	/// the ext-host's streamed `applyTestRunUpdates` records.
	pub(in crate::Environment::Runtime::TestProvider) fn StoreMainThreadResults(
		&self,

		RunIdentifier:&str,

		Results:&[TestResult::Struct],
	) {
		let State = &self.ApplicationState.Feature.MainThread.Testing;

		for Result in Results {
			let StateValue = TestRunStatusNumber(&Result.Status);

			let Record = json!({
				"duration": Result.DurationMs,
				"message": Result.ErrorMessage,
				"state": StateValue,
				"taskId": "run",
				"testId": Result.TestIdentifier,
			});

			State.Runs.UpdateEntry(RunIdentifier, |Run| {
				let Results = Run
					.entry("results".to_string())
					.or_insert_with(|| json!({}));

				if let Some(Object) = Results.as_object_mut() {
					Object
						.insert(Result.TestIdentifier.clone(), Record.clone());
				}
			});
		}
	}
}
