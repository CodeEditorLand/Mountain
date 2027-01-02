//! # LibraryMountain::Environment::Runtime::TestProvider::Methods::Runs::StoreMainThreadResults: merges parsed provider results into the shared MainThread testing run so the stored results and the run status reflect error envelopes

impl MountainEnvironment {
	/// Merges parsed provider results into the shared MainThread testing run so
	/// the stored results and the run status reflect error envelopes as well as
	/// the ext-host's streamed `applyTestRunUpdates` records.
	#[cfg(not(feature = "ReactorMainThread"))]
	pub(crate) fn StoreMainThreadResults(
		&self,

		RunIdentifier: &str,

		Results: &[TestResult::TestProviderTestResultRowType],
	) {
		for Result in Results {
			let StateValue = TestRunStatusNumber(&Result.Status);

			let Record = json!({
				"duration": Result.DurationMs,
				"message": Result.ErrorMessage,
				"state": StateValue,
				"taskId": "run",
				"testID": Result.TestIdentifier,
			});

			(&self.ApplicationState.Feature.MainThread.Testing)
				.Runs
				.UpdateEntry(RunIdentifier, |Run| {
					if let Some(Object) = Run
						.entry("results".to_string())
						.or_insert_with(|| json!({}))
						.as_object_mut()
					{
						Object.insert(
							Result.TestIdentifier.clone(),
							Record.clone(),
						);
					}
				});
		}
	}

	/// `ReactorMainThread` mode: the same merge, awaiting each typed
	/// `UpdateEntry` command so a following read of the run observes the
	/// merged results.
	#[cfg(feature = "ReactorMainThread")]
	pub(crate) async fn StoreMainThreadResults(
		&self,

		RunIdentifier: &str,

		Results: &[TestResult::TestProviderTestResultRowType],
	) {
		for Result in Results {
			let StateValue = TestRunStatusNumber(&Result.Status);

			let Record = json!({
				"duration": Result.DurationMs,
				"message": Result.ErrorMessage,
				"state": StateValue,
				"taskId": "run",
				"testID": Result.TestIdentifier,
			});

			let TestIdentifier = Result.TestIdentifier.clone();

			(&self.ApplicationState.Feature.MainThread.Testing)
				.Runs
				.UpdateEntry(RunIdentifier, move |Run| {
					if let Some(Object) = Run
						.entry("results".to_string())
						.or_insert_with(|| json!({}))
						.as_object_mut()
					{
						Object.insert(TestIdentifier.clone(), Record.clone());
					}
				})
				.await;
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
	Helpers::TestRunStatusNumber::Fn as TestRunStatusNumber,
	TestResult,
};
use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
