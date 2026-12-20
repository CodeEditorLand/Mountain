//! # Mountain::Environment::TestProvider: `Testing::Trait` controller registry and run routing
//!
//! ## Contract
//!
//! - Declares the DTO children `TestControllerState`, `TestProviderState`,
//!   `TestResult`, `TestRun` and `TestRunStatus`, and implements
//!   `Testing::Trait` for `MountainEnvironment`.
//! - `RegisterTestController(<ControllerId>, <Label>) -> Result<(),
//!   Error_Common::Enum>`: stores a controller with sidecar `cocoon-main`,
//!   `IsActive: true` and supported types `unit`/`integration`, then emits
//!   `TestRegistered`.
//! - `RunTests(<ControllerId>, <Request>) -> Result<(), Error_Common::Enum>`:
//!   looks up the controller, mints a UUID run id, records a `Queued` run,
//!   emits `TestRunStarted`, and either runs it through `RunProxiedTests` or
//!   marks it `Skipped` when no sidecar is attached.
//! - `RunProxiedTests`: marks the run `Running`, reverse-calls Cocoon
//!   `ExtHostTesting$runTests` with a 300 s timeout, stores the parsed
//!   `Vec<TestResult>`, computes the final status and emits
//!   `TestRunStatusChanged`.
//! - `CalculateRunStatus`: empty results -> `Passed`; any `Errored` ->
//!   `Errored`; else any `Failed` -> `Failed`; else `Passed`; unknown run ->
//!   `Errored`.
//! - Refuses an unknown controller with `TestControllerNotFound` and an unknown
//!   run id with `TestRunNotFound`; emit failures return `IPCError` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Native (sidecar-less) controllers are not executed; their runs end as
//!   `Skipped`.
//! - Test run records are never removed from `ActiveRuns`, including completed
//!   runs.
//! - `RegisterTestController` always assigns `cocoon-main` as the sidecar.
//! - Result-parse failures and status-update failures inside `RunProxiedTests`
//!   are logged and swallowed; only the proxy failure returns `Err`.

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

use Common::{
	Error::Common as Error_Common,
	IPC::{DTO::Target, SkyEvent},
	Testing,
	Testing::Trait as _,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};
use uuid::Uuid;

use super::MountainEnvironment::MountainEnvironment;
use crate::{
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::CreateEffectForRequest::Utilities::Proxy::ProxyCocoon,
	dev_log,
};

#[async_trait]
impl Testing::Trait for MountainEnvironment {
	/// Registers a test controller owned by `cocoon-main` and emits
	/// `TestRegistered`.
	///
	/// # Errors
	///
	/// Returns `IPCError` when the event cannot be emitted.
	async fn RegisterTestController(
		&self,

		ControllerID:String,

		Label:String,
	) -> Result<(), Error_Common::Enum> {
		dev_log!(
			"extensions",
			"[TestProvider] Registering test controller '{}' with label '{}'",
			ControllerID,
			Label
		);

		let SideCarIdentifier = Some("cocoon-main".to_string());

		let ControllerState = TestControllerState::Struct {
			ControllerIdentifier:ControllerID.clone(),

			IsActive:true,

			Label,

			SideCarIdentifier,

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
				Error_Common::Enum::IPCError {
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

	/// Starts a test run for the named controller.
	///
	/// Proxied controllers run through Cocoon; controllers without a sidecar
	/// are marked `Skipped`.
	///
	/// # Errors
	///
	/// Returns `TestControllerNotFound` for an unknown controller, `IPCError`
	/// when `TestRunStarted` cannot be emitted or the proxy call fails.
	async fn RunTests(
		&self,

		ControllerIdentifier:String,

		TestRunRequest:Value,
	) -> Result<(), Error_Common::Enum> {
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
					Error_Common::Enum::TestControllerNotFound {
						ControllerIdentifier:ControllerIdentifier.clone(),
					}
				})?
		};

		let RunIdentifier = Uuid::new_v4().to_string();

		let TestRunRecord = TestRun::Struct {
			ControllerIdentifier:ControllerIdentifier.clone(),

			Results:std::collections::HashMap::new(),

			RunIdentifier:RunIdentifier.clone(),

			StartedAt:std::time::Instant::now(),

			Status:TestRunStatus::Enum::Queued,
		};

		{
			let mut StateGuard =
				self.ApplicationState.TestProviderState.write();

			StateGuard.ActiveRuns.insert(RunIdentifier.clone(), TestRunRecord);
		}

		self.ApplicationHandle
			.emit(
				SkyEvent::Enum::TestRunStarted.AsStr(),

				json!({ "ControllerIdentifier": ControllerIdentifier, "RunIdentifier": RunIdentifier }),
			)
			.map_err(|Error| {
				Error_Common::Enum::IPCError { Description:format!("Failed to emit test run started event: {}", Error) }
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
	/// Runs a registered test run through the sidecar and stores its results.
	///
	/// # Errors
	///
	/// Returns `IPCError` when the Cocoon reverse-RPC fails; result-parse and
	/// status-update failures are logged and swallowed.
	async fn RunProxiedTests(
		&self,

		SideCarIdentifier:&str,

		RunIdentifier:&str,

		TestRunRequest:Value,
	) -> Result<(), Error_Common::Enum> {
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

		match ProxyCocoon(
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

				Err(Error_Common::Enum::IPCError { Description:Error })
			},
		}
	}

	/// Sets the status of an active run and emits `TestRunStatusChanged`.
	///
	/// # Errors
	///
	/// Returns `TestRunNotFound` for an unknown run id and `IPCError` when the
	/// event cannot be emitted.
	async fn UpdateRunStatus(
		&self,

		RunIdentifier:&str,

		Status:TestRunStatus::Enum,
	) -> Result<(), Error_Common::Enum> {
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
						Error_Common::Enum::IPCError {
							Description:format!(
								"Failed to emit test status change event: {}",
								Error
							),
						}
					})?;

				Ok(())
			},

			None => {
				Err(Error_Common::Enum::TestRunNotFound {
					RunIdentifier:RunIdentifier.to_string(),
				})
			},
		}
	}

	/// Inserts per-test results into an active run, keyed by test identifier.
	///
	/// # Errors
	///
	/// Returns `TestRunNotFound` for an unknown run id.
	async fn StoreTestResults(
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

	/// Derives a run's final status from its stored per-test results.
	///
	/// Empty results are `Passed`; any `Errored` result wins over `Failed`;
	/// an unknown run id returns `Errored`.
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
