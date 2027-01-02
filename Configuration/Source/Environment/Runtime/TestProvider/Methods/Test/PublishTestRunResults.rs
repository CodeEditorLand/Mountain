//! # LibraryMountain::Environment::Runtime::TestProvider::Methods::Test::PublishTestRunResults: publishes a terminal run's result state to the extension host once and moves the run to the `ResultsPublished` phase

impl MountainEnvironment {
	/// Publishes a terminal run's real result state to the extension host
	/// (`ExtHostTesting.$publishTestResults`) once and moves the run to the
	/// `ResultsPublished` phase. Returns whether a publish was sent.
	pub(crate) async fn PublishTestRunResults(&self, RunID: &str) -> bool {
		let State = &self.ApplicationState.Feature.MainThread.Testing;

		let Some(Run) = State.Runs.Get(RunID) else {
			return false;
		};

		let Phase = Run.get("phase").and_then(Value::as_str).unwrap_or("");

		if Phase == "ResultsPublished" || Phase == "RunDisposed" {
			return false;
		}

		if !(Run.get("finishedAt").is_some()
			|| matches!(
				Run.get("status").and_then(Value::as_str).unwrap_or(""),
				"passed" | "failed" | "skipped" | "errored" | "cancelled"
			)) {
			return false;
		}

		let Serialized = self.SerializeTestRun(RunID, &Run);

		let Sent = self
			.SendTestingNotification("publishTestResults", json!([Serialized]))
			.await;

		if Sent {
			crate::MainThreadWrite!(
				State.Runs,
				UpdateEntry(RunID, move |Entry| {
					Entry
						.insert("phase".to_string(), json!("ResultsPublished"));

					Entry.insert(
						"resultsPublishedAt".to_string(),
						json!(NowMillis()),
					);
				})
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

use super::super::super::{
	super::super::MountainEnvironment::{
		MountainEnvironment,
		SubscriptionProvider,
	},
	Helpers::NowMillis::Fn as NowMillis,
};
use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
