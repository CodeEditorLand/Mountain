//! # LibraryMountain::Environment::Runtime::TestProvider::Methods::Runs::RunProxiedTests: runs a registered test run through the sidecar and stores its results

impl MountainEnvironment {
	/// Runs a registered test run through the sidecar and stores its results.
	///
	/// # Errors
	///
	/// Returns `IPCError` when the Cocoon reverse-RPC fails; result-parse and
	/// status-update failures are logged and swallowed.
	pub(crate) async fn RunProxiedTests(
		&self,

		SideCarIdentifier: &str,

		ControllerIdentifier: &str,

		ProfileIdentifier: &str,

		RunIdentifier: &str,

		TestRunRequest: Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		dev_log!(
			"extensions",
			"[TestProvider] Running proxied tests for run '{}' on sidecar '{}'",
			RunIdentifier,
			SideCarIdentifier
		);

		let _ = Self::UpdateRunStatus(
			self,
			RunIdentifier,
			TestRunStatus::TestProviderTestRunStatusEnumType::Running,
		)
		.await;

		let run_time: Arc<ApplicationRunTime> = self
			.ApplicationHandle
			.state::<Arc<ApplicationRunTime>>()
			.inner()
			.clone();

		let Include = TestRunRequest
			.get("include")
			.or_else(|| TestRunRequest.get("testIDs"))
			.cloned()
			.unwrap_or_else(|| json!([ControllerIdentifier]));

		// The vanilla reverse bridge (`RunControllerTestsOf`) reads
		// `include`/`exclude` from `TestRunRequest`, so normalize the provider
		// request into that shape while keeping the run id stable.
		let HostRequest = json!({
			"controllerID": ControllerIdentifier,
			"exclude": TestRunRequest
			.get("exclude")
			.or_else(|| TestRunRequest.get("excludeExtIds"))
			.cloned()
			.unwrap_or_else(|| json!([])),
			"include": Include,
			"profileId": ProfileIdentifier,
		});

		let RPCParams = json!({
			"ControllerIdentifier": ControllerIdentifier,
			"ProfileIdentifier": ProfileIdentifier,
			"RunIdentifier": RunIdentifier,
			"TestRunRequest": HostRequest,
		});

		let IPCProvider: Arc<dyn Common::IPC::Provider::IPCProviderTrait> =
			run_time.Environment.Require();

		let Response = IPCProvider
			.SendRequestToSideCar(
				SideCarIdentifier.to_string(),
				format!(
					"{}$runControllerTests",
					Target::Enum::ExtHostTesting.GetTargetPrefix()
				),
				RPCParams,
				300000,
			)
			.await
			.map_err(|Error| format!("{:?}", Error));

		// `$applyTestRunUpdates` is a fire-and-forget notification from the
		// ext host; give it a short window to land in the shared MainThread
		// testing run before deriving the final status.
		for _ in 0..10 {
			if self
				.ApplicationState
				.Feature
				.MainThread
				.Testing
				.Runs
				.Get(RunIdentifier)
				.map(|Run| {
					Run.get("results")
						.and_then(Value::as_object)
						.map(|Map| !Map.is_empty())
						.unwrap_or(false)
				})
				.unwrap_or(false)
			{
				break;
			}

			tokio::time::sleep(std::time::Duration::from_millis(25)).await;
		}

		let mut ParseFailed = false;

		match &Response {
			Ok(ResponseValue) => {
				match serde_json::from_value::<
					Vec<TestResult::TestProviderTestResultRowType>,
				>(ResponseValue.clone())
				{
					Ok(Results) => {
						let _ = Self::StoreTestResults(
							self,
							RunIdentifier,
							Results.clone(),
						)
						.await;

						#[cfg(not(feature = "ReactorMainThread"))]
						Self::StoreMainThreadResults(
							self,
							RunIdentifier,
							&Results,
						);

						#[cfg(feature = "ReactorMainThread")]
						Self::StoreMainThreadResults(
							self,
							RunIdentifier,
							&Results,
						)
						.await;

						if !Results.is_empty() {
							let mut Updates: Vec<Value> = Vec::new();

							for Result in &Results {
								let StateValue =
									TestRunStatusNumber(&Result.Status);

								let Label = if Result.FullName.is_empty() {
									Result.TestIdentifier.clone()
								} else {
									Result.FullName.clone()
								};

								Updates.push(json!({
									"tests": [{
										"extID": Result.TestIdentifier,
										"label": Label,
										"range": null,
										"tags": [],
									}],
									"type": "tests",
								}));

								Updates.push(json!({
									"duration": Result.DurationMs,
									"state": StateValue,
									"taskId": "run",
									"testID": Result.TestIdentifier,
									"type": "state",
								}));
							}

							let _ = crate::IPC::SkyEmit::LogSkyEmit(
								&self.ApplicationHandle,
								"sky://tests/run-updated",
								json!({
									"controllerID": ControllerIdentifier,
									"runId": RunIdentifier,
									"updates": Updates,
								}),
							);
						}
					},

					Err(_) => {
						ParseFailed = true;

						dev_log!(
							"extensions",
							"error: [TestProvider] Failed to parse test \
							 results for run '{}'",
							RunIdentifier
						);
					},
				}
			},

			Err(Error) => {
				dev_log!(
					"extensions",
					"error: [TestProvider] Failed to run tests: {}",
					Error
				);
			},
		}

		// Read the real per-test outcomes from the shared MainThread testing
		// registry, which the ext host's `$applyTestRunUpdates` notifications
		// populated while the run was in flight.
		let (Controller, Results) = {
			let Run = (&self.ApplicationState.Feature.MainThread.Testing)
				.Runs
				.Get(RunIdentifier);

			let Results = Run
				.as_ref()
				.and_then(|Each| Each.get("results"))
				.cloned()
				.unwrap_or_else(|| json!({}));

			(
				Run.as_ref()
					.and_then(|Each| Each.get("controllerID"))
					.and_then(Value::as_str)
					.unwrap_or(ControllerIdentifier)
					.to_string(),
				Results,
			)
		};

		let StatusName = if Response.is_err() || ParseFailed {
			"errored"
		} else {
			RunStatusFromResults(&Results)
		};

		let FinalStatus = match StatusName {
			"errored" => {
				TestRunStatus::TestProviderTestRunStatusEnumType::Errored
			},

			"failed" => {
				TestRunStatus::TestProviderTestRunStatusEnumType::Failed
			},

			"skipped" => {
				TestRunStatus::TestProviderTestRunStatusEnumType::Skipped
			},

			_ => TestRunStatus::TestProviderTestRunStatusEnumType::Passed,
		};

		let _ = Self::UpdateRunStatus(self, RunIdentifier, FinalStatus).await;

		crate::MainThreadWrite!(
			self.ApplicationState.Feature.MainThread.Testing.Runs,
			Update(RunIdentifier, move |Entry| {
				if let Some(Object) = Entry.as_object_mut() {
					Object.insert(
						"status".to_string(),
						Value::String(StatusName.to_string()),
					);

					Object.insert("finishedAt".to_string(), json!(NowMillis()));
				}
			})
		);

		let _ = crate::IPC::SkyEmit::LogSkyEmit(
			&self.ApplicationHandle,
			SkyEvent::Enum::TestsRunEnded.AsStr(),
			json!({
				"controllerID": Controller,
				"results": Results,
				"runId": RunIdentifier,
				"status": StatusName,
			}),
		);

		// The run is terminal now; keep `ActiveRuns` limited to in-flight runs
		// and prune the oldest finished records in the shared run registry.
		#[cfg(not(feature = "ReactorTestProvider"))]
		let _ = {
			self.ApplicationState
				.TestProviderState
				.write()
				.ActiveRuns
				.remove(RunIdentifier);
		};

		#[cfg(feature = "ReactorTestProvider")]
		let _ = {
			let Handle =
				self.ApplicationState.TestProviderState.read().Handle.clone();

			Handle.RemoveRun(RunIdentifier).await;
		};

		let _ = self.PublishTestRunResults(RunIdentifier).await;

		self.RetainFinishedRunsAndDispose().await;

		dev_log!(
			"extensions",
			"[TestProvider] Test run '{}' completed with status {:?}",
			RunIdentifier,
			FinalStatus
		);

		if let Err(Error) = Response {
			return Err(Error_Common::ErrorCommon::IPCError {
				Description: Error,
			});
		}

		Ok(())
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
	Helpers::{
		NowMillis::Fn as NowMillis,
		RunStatusFromResults::Fn as RunStatusFromResults,
		TestRunStatusNumber::Fn as TestRunStatusNumber,
	},
	TestResult,
	TestRunStatus,
};
use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
