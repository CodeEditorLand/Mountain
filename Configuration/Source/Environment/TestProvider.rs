//! # TestProvider (Environment)
//!
//! `Testing::Controller::Trait` impl for `MountainEnvironment`. Hosts the
//! controller registry and routes test runs through proxied sidecars
//! (extension-provided test frameworks). Native Rust controllers are
//! not yet supported - they short-circuit to `Skipped`.
//!
//! Layout (one export per file, file name = identity):
//! - `TestControllerState::Struct` - per-controller registration.
//! - `TestRunStatus::Enum` - Queued / Running / Passed / Failed / Skipped /
//!   Errored.
//! - `TestResult::Struct` - per-test outcome.
//! - `TestRun::Struct` - active test run record.
//! - `TestProviderState::Struct` - aggregate controller + active-runs map, held
//!   inside `ApplicationState` behind a `RwLock`.
//!
//! The trait impl `Testing::Controller::Trait for MountainEnvironment` and its
//! private helpers stay in this parent file; they are dispatched via
//! the trait, not directly addressable, so they don't need atomic
//! split for navigability.
//!
//! VS Code reference:
//! - `vs/workbench/contrib/testing/common/testService.ts`,
//! - `vs/workbench/contrib/testing/common/testTypes.ts`.
//!
//! Schema index: `TestProvider` declares its child modules.

/// Test controller registration - stores identifier, label, owning sidecar,
/// and active state in `ApplicationState`.
pub mod TestControllerState;

/// Aggregate state - holds the controller registry and active-runs map behind
/// a `tokio::sync::RwLock`.
pub mod TestProviderState;

/// Per-test outcome - identifier, name, status, optional duration and error
/// details.
pub mod TestResult;

/// Active test run record - run identifier, controller, status, start instant,
/// and per-test results map.
pub mod TestRun;

/// Lifecycle state enum - Queued → Running → terminal (Passed/Failed/
/// Skipped/Errored).
pub mod TestRunStatus;

use std::sync::Arc;

use CommonLibrary::{
	Error::Common,
	IPC::{DTO::Target, SkyEvent},
	Testing,
	Testing::Controller::Trait as _,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};
use uuid::Uuid;

use super::MountainEnvironment::MountainEnvironment;
use crate::{
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::CreateEffectForRequest::Utilities::Proxy::proxy_cocoon,
	dev_log,
};

#[async_trait]
impl Testing::Controller::Trait for MountainEnvironment {
	async fn RegisterTestController(
		&self,

		ControllerID:String,

		Label:String,
	) -> Result<(), Common::Enum> {
		dev_log!(
			"extensions",
			"[TestProvider] Registering test controller '{}' with label '{}'",
			ControllerID,
			Label
		);

		let SideCarIdentifier = Some("cocoon-main".to_string());

		let ControllerState = TestControllerState::Struct {
			ControllerIdentifier:ControllerID.clone(),

			Label,

			SideCarIdentifier,

			IsActive:true,

			SupportedTestTypes:vec![
				"unit".to_string(),
				"integration".to_string(),
			],
		};

		let mut StateGuard = self.ApplicationState.TestProviderState.write();

		StateGuard.Controllers.insert(ControllerID.clone(), ControllerState);

		drop(StateGuard);

		self.ApplicationHandle
			.emit(
				SkyEvent::Enum::TestRegistered.AsStr(),
				json!({ "ControllerIdentifier": ControllerID }),
			)
			.map_err(|Error| {
				Common::Enum::IPCError {
					Description:format!(
						"Failed to emit test registration event: {}",
						Error
					),
				}
			})?;

		dev_log!(
			"extensions",
			"[TestProvider] Test controller '{}' registered successfully",
			ControllerID
		);

		Ok(())
	}

	async fn RunTests(
		&self,

		ControllerIdentifier:String,

		TestRunRequest:Value,
	) -> Result<(), Common::Enum> {
		dev_log!(
			"extensions",
			"[TestProvider] Running tests for controller '{}': {:?}",
			ControllerIdentifier,
			TestRunRequest
		);

		let ControllerState = {
			let StateGuard = self.ApplicationState.TestProviderState.read();

			StateGuard
				.Controllers
				.get(&ControllerIdentifier)
				.cloned()
				.ok_or_else(|| {
					Common::Enum::TestControllerNotFound {
						ControllerIdentifier:ControllerIdentifier.clone(),
					}
				})?
		};

		let RunIdentifier = Uuid::new_v4().to_string();

		let TestRunRecord = TestRun::Struct {
			RunIdentifier:RunIdentifier.clone(),

			ControllerIdentifier:ControllerIdentifier.clone(),

			Status:TestRunStatus::Enum::Queued,

			StartedAt:std::time::Instant::now(),

			Results:std::collections::HashMap::new(),
		};

		{
			let mut StateGuard =
				self.ApplicationState.TestProviderState.write();

			StateGuard.ActiveRuns.insert(RunIdentifier.clone(), TestRunRecord);
		}

		self.ApplicationHandle
			.emit(
				SkyEvent::Enum::TestRunStarted.AsStr(),

				json!({ "RunIdentifier": RunIdentifier, "ControllerIdentifier": ControllerIdentifier }),
			)
			.map_err(|Error| {
				Common::Enum::IPCError { Description:format!("Failed to emit test run started event: {}", Error) }
			})?;

		match &ControllerState.SideCarIdentifier {
			Some(SideCarIdentifier) => {
				Self::RunProxiedTests(
					self,
					SideCarIdentifier,
					&RunIdentifier,
					TestRunRequest,
				)
				.await?;
			},

			None => {
				dev_log!(
					"extensions",
					"warn: [TestProvider] Native test controllers not yet \
					 implemented for '{}'",
					ControllerIdentifier
				);

				let _ = Self::UpdateRunStatus(
					self,
					&RunIdentifier,
					TestRunStatus::Enum::Skipped,
				)
				.await;
			},
		}

		Ok(())
	}
}

impl MountainEnvironment {
	async fn RunProxiedTests(
		&self,

		SideCarIdentifier:&str,

		RunIdentifier:&str,

		TestRunRequest:Value,
	) -> Result<(), Common::Enum> {
		dev_log!(
			"extensions",
			"[TestProvider] Running proxied tests for run '{}' on sidecar '{}'",
			RunIdentifier,
			SideCarIdentifier
		);

		let _ = Self::UpdateRunStatus(
			self,
			RunIdentifier,
			TestRunStatus::Enum::Running,
		)
		.await;

		let run_time:Arc<ApplicationRunTime> = self
			.ApplicationHandle
			.state::<Arc<ApplicationRunTime>>()
			.inner()
			.clone();

		let RPCParams = json!({ "RunIdentifier": RunIdentifier, "TestRunRequest": TestRunRequest });

		match proxy_cocoon(
			&run_time,
			Target::Enum::ExtHostTesting,
			"runTests",
			RPCParams,
			300000,
		)
		.await
		{
			Ok(Response) => {
				match serde_json::from_value::<Vec<TestResult::Struct>>(
					Response,
				) {
					Ok(Results) => {
						let _ = Self::StoreTestResults(
							self,
							RunIdentifier,
							Results,
						)
						.await;

						let FinalStatus =
							Self::CalculateRunStatus(self, RunIdentifier).await;

						let _ = Self::UpdateRunStatus(
							self,
							RunIdentifier,
							FinalStatus,
						)
						.await;

						dev_log!(
							"extensions",
							"[TestProvider] Test run '{}' completed with \
							 status {:?}",
							RunIdentifier,
							FinalStatus
						);
					},

					Err(_) => {
						dev_log!(
							"extensions",
							"error: [TestProvider] Failed to parse test \
							 results for run '{}'",
							RunIdentifier
						);

						let _ = Self::UpdateRunStatus(
							self,
							RunIdentifier,
							TestRunStatus::Enum::Errored,
						)
						.await;
					},
				}

				Ok(())
			},

			Err(Error) => {
				dev_log!(
					"extensions",
					"error: [TestProvider] Failed to run tests: {}",
					Error
				);

				let _ = Self::UpdateRunStatus(
					self,
					RunIdentifier,
					TestRunStatus::Enum::Errored,
				)
				.await;

				Err(Common::Enum::IPCError { Description:Error })
			},
		}
	}

	async fn UpdateRunStatus(
		&self,

		RunIdentifier:&str,

		Status:TestRunStatus::Enum,
	) -> Result<(), Common::Enum> {
		let mut StateGuard = self.ApplicationState.TestProviderState.write();

		match StateGuard.ActiveRuns.get_mut(RunIdentifier) {
			Some(TestRunRecord) => {
				TestRunRecord.Status = Status;

				drop(StateGuard);

				self.ApplicationHandle
					.emit(
						SkyEvent::Enum::TestRunStatusChanged.AsStr(),
						json!({ "RunIdentifier": RunIdentifier, "Status": Status }),
					)
					.map_err(|Error| {
						Common::Enum::IPCError {
							Description:format!(
								"Failed to emit test status change event: {}",
								Error
							),
						}
					})?;

				Ok(())
			},

			None => {
				Err(Common::Enum::TestRunNotFound {
					RunIdentifier:RunIdentifier.to_string(),
				})
			},
		}
	}

	async fn StoreTestResults(
		&self,

		RunIdentifier:&str,

		Results:Vec<TestResult::Struct>,
	) -> Result<(), Common::Enum> {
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
				Err(Common::Enum::TestRunNotFound {
					RunIdentifier:RunIdentifier.to_string(),
				})
			},
		}
	}

	async fn CalculateRunStatus(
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

					let HasErrored = TestRunRecord
						.Results
						.values()
						.any(|R| R.Status == TestRunStatus::Enum::Errored);

					if HasErrored {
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
