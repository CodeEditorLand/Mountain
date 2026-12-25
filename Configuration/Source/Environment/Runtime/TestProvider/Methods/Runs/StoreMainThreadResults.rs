//! # LibraryMountain::Environment::Runtime::TestProvider::Methods::Runs::StoreMainThreadResults: leaf

impl MountainEnvironment {
	/// Merges parsed provider results into the shared MainThread testing run so
	/// the stored results and the run status reflect error envelopes as well as
	/// the ext-host's streamed `applyTestRunUpdates` records.
	pub(crate) fn StoreMainThreadResults(
		&self,

		RunIdentifier:&str,

		Results:&[TestResult::Struct],
	) {
		for Result in Results {
			let StateValue = TestRunStatusNumber(&Result.Status);

			let Record = json!({
				"duration": Result.DurationMs,
				"message": Result.ErrorMessage,
				"state": StateValue,
				"taskId": "run",
				"testId": Result.TestIdentifier,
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
}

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

use super::super::super::super::{
	super::super::MountainEnvironment::{
		MountainEnvironment,
		SubscriptionProvider,
	},
	Helpers::TestRunStatusNumber::Fn as TestRunStatusNumber,
	TestResult,
};
use crate::{
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
