//! # LibraryMountain::Environment::TestProvider: `Testing::Trait` controller registry and run routing
//!
//! ## Contract
//!
//! - Declares the DTO children `TestControllerState`, `TestResult`, `TestRun`
//!   and `TestRunStatus`, and implements `Testing::Trait` for
//!   `MountainEnvironment`.
//! - `RegisterTestController(<ControllerID>, <Label>) -> Result<(),
//!   Error_Common::Enum>`: stores a controller with sidecar `cocoon-main`,
//!   `IsActive: true` and supported types `unit`/`integration`, mirrors it into
//!   `Feature.MainThread.Testing.Controllers`, then emits `TestRegistered`
//!   plus `TestsControllerCreated` (`sky://tests/controller-created`) so Sky
//!   registers the controller adapter.
//! - `RunTests(<ControllerID>, <Request>) -> Result<(), Error_Common::Enum>`:
//!   looks up the controller, mints a numeric `test-run-<N>` run id from
//!   `Feature.MainThread.Testing.NextRunID` (so `GetTestRuns`/`EndTestRun`
//!   can address it by numeric handle), records a `Queued` run,
//!   mirrors it into `Feature.MainThread.Testing.Runs` (shared with
//!   `MainThreadTesting`), emits `TestRunStarted` plus `TestsRunStarted`
//!   (`sky://tests/run-started`) with the run/profile/include/exclude shape,
//!   and either runs it through `RunProxiedTests` or marks it `Skipped` (and
//!   emits `TestsRunEnded`) when no sidecar is attached. A sidecar-less
//!   (native) controller is an explicit unsupported outcome: the run records
//!   `status: "skipped"`, `unsupported: true` and a `reason`, and
//!   `TestsRunEnded` carries the same `unsupported`/`reason` fields so Sky and
//!   diagnostics can tell "no runner" apart from a user-requested skip. The
//!   `ActiveRuns`
//!   entry is dropped once the run reaches a terminal status (proxy finish,
//!   skipped native run or `EndTestRun`).
//! - `RunProxiedTests`: marks the run `Running`, resolves the ext-host run
//!   profile (from `profileId` on the request or the first profile published
//!   for the controller in `ApplicationState.Feature.MainThread.Testing`),
//!   reverse-calls Cocoon `ExtHostTesting$runControllerTests` with
//!   `{ ControllerIdentifier, ProfileIdentifier, RunIdentifier,
//!   TestRunRequest }` (normalized `include`/`exclude`) and a 300 s timeout,
//!   merges the returned error envelopes into the shared MainThread run, reads
//!   the real per-test outcomes that `MainThreadTesting.applyTestRunUpdates`
//!   stored there, computes the final status, stores it in both registries
//!   and emits `TestsRunEnded` (`sky://tests/run-ended`) plus
//!   `TestRunStatusChanged`.
//! - `CalculateRunStatus`: empty results -> `Passed`; any `Errored` ->
//!   `Errored`; else any `Failed` -> `Failed`; else `Passed`; unknown run ->
//!   `Errored`.
//! - `RegisterTestFollowupProvider(<ProviderHandle>, <SideCarIdentifier>) ->
//!   Result<(), Error_Common::Enum>`: stores `{ handle, sidecar }` in
//!   `Feature.MainThread.Services.TestFollowupProviders` and emits
//!   `TestPayload` (`sky://test/payload`).
//! - `CreateTestRun(<ControllerID>, <Request>) -> Result<u32, Error_Common::Enum>`:
//!   validates the controller in `TestProviderState.Controllers` or
//!   `Feature.MainThread.Testing.Controllers`, mints a numeric handle from
//!   `Feature.MainThread.Testing.NextRunID`, stores a queued run under
//!   `test-run-<N>` in `Feature.MainThread.Testing.Runs` (same shape as
//!   `MainThreadTesting`), emits `TestsRunStarted` (`sky://tests/run-started`)
//!   and returns the handle.
//! - `EndTestRun(<RunID>) -> Result<(), Error_Common::Enum>`: resolves
//!   `test-run-<RunID>` (or `TestRunNotFound`), derives the terminal status
//!   from the run's results map, stores `status`/`finishedAt` and emits
//!   `TestsRunEnded` (`sky://tests/run-ended`).
//! - `PublishTestResults(<RunID>, <Results>) -> Result<(), Error_Common::Enum>`:
//!   resolves the run (or `TestRunNotFound`), stores each result in the run's
//!   `results` map keyed by test id, emits one `TestsResult`
//!   (`sky://tests/result`) per result, and emits `TestsRunUpdated`
//!   (`sky://tests/run-updated`) with synthetic test items plus state updates
//!   so Sky can apply per-test states to numeric-handle runs.
//! - Extension-host testing callbacks (state machine `RunStarted` ->
//!   `ResultsPublished` -> `RunDisposed`/`Cancelled`): every run record
//!   starts with `phase: "RunStarted"`. When a run reaches a terminal state
//!   (`RunProxiedTests`, `EndTestRun`, the skipped native arm, and the
//!   `MainThreadTesting` `runTests`/`finishedExtensionTestRun` arms) Mountain
//!   builds the vanilla `ISerializedTestResults` shape from the real stored
//!   `results` map and `Items` registry (`SerializeTestRun`) and sends
//!   `ExtHostTesting$publishTestResults` to Cocoon
//!   (`PublishTestRunResults`), which fires the extension host's
//!   `onDidChangeTestResults`; the run then records
//!   `phase: "ResultsPublished"` and `resultsPublishedAt`. A publish is sent
//!   at most once per run and only for terminal runs with a `finishedAt`
//!   (or terminal `status`); no result item is invented.
//!   `SerializeTestRun` fills each serialized task state's `messages` from the
//!   run's stored `$appendTestMessagesInRun` entries keyed by
//!   `(taskId, testId)`, attaches each task's real output buffers from the
//!   stored `$appendOutputToRun` entries as `output`, and sets each task's
//!   `hasCoverage` from the stored `$appendCoverage` entries naming that task
//!   (per-task, not run-wide).
//! - `RetainFinishedRunsAndDispose` prunes finished runs and sends
//!   `ExtHostTesting$disposeRun` for every removed run id; `DisposeTestRun`
//!   sends the notification and marks a retained record
//!   `phase: "RunDisposed"`. `MainThreadTesting.unregisterTestController`
//!   disposes each removed run.
//! - `DefaultRunProfiles` builds `{ controllerId: [profileId, ...] }` from the
//!   published profiles marked `isDefault` and `PublishDefaultRunProfiles`
//!   sends it as `ExtHostTesting$setDefaultRunProfiles` after profile
//!   publish/update/remove and controller unregistration, so the extension
//!   host's `TestRunProfile.isDefault` view follows Mountain's profile state.
//! - `SendTestingNotification` is the one fire-and-forget sender
//!   (`ExtHostTesting$<Method>`); it resolves the sidecar that owns the
//!   controller/run named by the payload through `TestingSideCarFor` and falls
//!   back to `cocoon-main`. Transport failures are logged at warn level and
//!   swallowed. The `ResultsPublished` mark is only written when the
//!   notification send succeeded, so a disconnected sidecar leaves the run
//!   eligible for a later publish.
//! - `UpdateTestItems(<ControllerID>, <Items>) -> Result<(), Error_Common::Enum>`:
//!   validates the controller, stores each item in
//!   `Feature.MainThread.Testing.Items` keyed by test id with a `controllerId`
//!   field, and emits `TestPayload` with `{ kind: "testItemsUpdated", ... }`.
//! - `GetTestResults() -> Result<Value, Error_Common::Enum>`: returns
//!   `{ runs, results, providerRuns }` from `Feature.MainThread.Testing.Runs`
//!   plus the in-flight runs in `TestProviderState.ActiveRuns` (completed
//!   runs are removed from that registry).
//! - `GetTestItems(<ControllerID>) -> Result<Vec<Testing::DTO::TestItem>, ...>`:
//!   maps the stored item JSON to `TestItem`; an unknown controller with no
//!   items returns `TestControllerNotFound`.
//! - `RefreshTestController(<ControllerID>) -> Result<(), Error_Common::Enum>`:
//!   validates the controller, reverse-calls Cocoon `test.refreshTests` with
//!   `{ controllerId }` (30 s timeout; the existing Cocoon reverse route maps
//!   it to `ExtHostTesting.$refreshTests`) for a sidecar-backed controller,
//!   records the reverse state (`refreshStatus` `refreshing -> completed |
//!   failed`, `refreshRequestedAt`, `lastRefreshedAt`, `refreshCount`,
//!   `lastRefreshError`) on the MainThread testing controller entry, and
//!   emits `TestPayload` with `{ kind: "refreshTestController", controllerId,
//!   status }`. A sidecar-less native controller has no runner to refresh:
//!   the controller entry is marked `refreshStatus: "unsupported"` and the
//!   payload carries `status: "unsupported"` plus a reason; a failed reverse
//!   call emits `status: "failed"` and returns `IPCError`.
//! - `GetTestRuns() -> Result<Vec<Testing::DTO::TestRun>, Error_Common::Enum>`:
//!   maps the numeric `test-run-<N>` runs from
//!   `Feature.MainThread.Testing.Runs` to `TestRun` DTOs.
//! - `OnDidChangeTestItems` / `OnDidCreateTestRun` / `OnDidEndTestRun` /
//!   `OnDidChangeTestResults`: record the listener handle through
//!   `SubscriptionProvider` under `tests.onDidChangeTestItems`,
//!   `tests.onDidCreateTestRun`, `tests.onDidEndTestRun` and
//!   `tests.onDidChangeTestResults` and return `Ok(())`.
//! - Refuses an unknown controller with `TestControllerNotFound` and an unknown
//!   run id with `TestRunNotFound`; emit failures return `IPCError` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Native (sidecar-less) controllers are not executed; their runs end as
//!   `Skipped` (logged as "Native test controllers not yet supported" and
//!   reported through `TestsRunEnded` with `unsupported: true` and a `reason`
//!   naming the missing runner), an explicit unsupported outcome rather than a
//!   fake pass. Mountain has no in-process test runner; native test execution
//!   would need a runner, so registration/state is kept but the run is refused
//!   by outcome. The run is still returned as `Ok(())` from `RunTests` because
//!   the run record and its terminal `Skipped` status are real state, not a
//!   transport failure.
//! - `ActiveRuns` holds only in-flight provider runs: a run is removed when
//!   it reaches a terminal status (proxy finish, skipped native run or
//!   `EndTestRun`) or when its controller is unregistered through the
//!   `MainThreadTesting` path. Completed runs remain in the shared
//!   `Feature.MainThread.Testing.Runs` registry and are pruned there to the
//!   most recent `MaxFinishedRuns` entries.
//! - `RegisterTestController` (and the `MainThreadTesting` mirror) still
//!   assigns `cocoon-main` as the sidecar because the `Testing::Trait`
//!   registration carries no sidecar argument; a controller registered for a
//!   different sidecar is not expressible through this trait. `RunTests`
//!   routes `$runControllerTests` and `SendTestingNotification` routes the
//!   run callbacks to the sidecar stored on the controller/run, falling back
//!   to `cocoon-main`.
//! - Result-parse failures and status-update failures inside `RunProxiedTests`
//!   are logged and swallowed; only the proxy failure returns `Err`.
//! - The ext host's `$runControllerTests` returns only per-request error
//!   envelopes; detailed per-test outcomes stream through
//!   `MainThreadTesting` (`applyTestRunUpdates`) into
//!   `Feature.MainThread.Testing.Runs[RunIdentifier].results` and are read
//!   back here after the proxy returns. `TestProviderState.ActiveRuns`
//!   mirrors only the parsed error envelopes and the final status.
//! - `GetTestRuns` exposes the numeric-handle runs from
//!   `Feature.MainThread.Testing.Runs` (both `CreateTestRun` and `RunTests`
//!   now key runs as `test-run-<N>`); `TestProviderState.ActiveRuns` is keyed
//!   by the same run id and appears in `GetTestResults().providerRuns` while
//!   the run is in flight.
//! - Result state numbers follow the extHost `TestResultState` encoding
//!   (`1`=Queued through `6`=Errored) used by `MainThreadTesting`;
//!   `GetTestItems` reads stored item JSON and synthesizes missing `label` /
//!   `children` defaults.
//! - `RefreshTestController` awaits the Cocoon `test.refreshTests` request and
//!   fails with `IPCError` when that request fails; it does not itself wait
//!   for the provider's re-published items (the ext host reports those later
//!   through `updateTestItems`). A sidecar-less native controller only records
//!   and emits the explicit `unsupported` state (no runner exists to refresh).
//! - Emit failures in the newer methods return `IPCError` even though the
//!   state mutation may already have happened.
//! - `PublishTestResults` emits one `sky://tests/result` per result and leaves
//!   the run status to `EndTestRun`.
//! - The `OnDid*` overrides record listener handles in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only and delivers
//!   nothing; test events fan out out-of-band through `sky://tests/*` channels
//!   and Cocoon testing notifications.
//! - `PublishTestRunResults` sends only a notification; it cannot confirm that
//!   the extension host handled `$publishTestResults` (Vine accepts the
//!   frame), so `ResultsPublished` means "handed to Cocoon", not "event
//!   observed". A run that is cancelled after `ResultsPublished` is not
//!   re-published. The workbench cancel path now goes through Mountain's
//!   standalone `cancelExtensionTestRun` Track effect
//!   (`MainThreadTesting`), which sends `$cancelExtensionTestRun` and
//!   finalizes the matching Mountain run record as `cancelled`; a cancel
//!   arriving only through Cocoon is reflected in Mountain once the ext host
//!   reports `$finishedExtensionTestRun`.
//! - `SerializeTestRun` flattens the run's stored per-test results into the
//!   vanilla `items` array (one entry per test id) and aligns each item's
//!   `tasks` array with the run's `tasks` registry (synthesizing the `run`
//!   task when no task record exists). Each task state's `messages` carries
//!   the stored serialized `ITestMessage` entries for that `(taskId, testId)`
//!   and each serialized task carries an `output` array of its stored output
//!   buffers (`{ location, output, testId }`); the vanilla ext host
//!   `TestResults.to` converter only reads error-type messages, so `output`
//!   and output-type messages are a Land extension for other consumers.
//!   `hasCoverage` is per task: true only for tasks named by a stored
//!   `$appendCoverage` entry; a task with no coverage entry is false.

/// Test controller registration - stores identifier, label, owning sidecar,
/// and active state in `ApplicationState`.
pub mod TestControllerState;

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
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC::{DTO::Target, Provider::Trait as _, SkyEvent},
	Testing,
	Testing::Trait as _,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};

use super::MountainEnvironment::MountainEnvironment;
use super::MountainEnvironment::SubscriptionProvider;
use crate::{
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Key for a numeric-handle test run (`test-run-<N>`).
fn TestRunKey(RunID:u32) -> String { format!("test-run-{}", RunID) }

/// Maps the extHost `TestResultState` numbers to camel-case names.
fn ResultStateName(State:u64) -> &'static str {
	match State {
		1 => "queued",

		2 => "running",

		3 => "passed",

		4 => "failed",

		5 => "skipped",

		6 => "errored",

		_ => "unset",
	}
}

/// Derives a run status from its per-test results map (same encoding as
/// `MainThreadTesting`).
fn RunStatusFromResults(Results:&Value) -> &'static str {
	let Some(Map) = Results.as_object() else {
		return "passed";
	};

	let mut Failed = false;

	let mut Errored = false;

	let mut Skipped = 0usize;

	for Entry in Map.values() {
		let State = Entry
			.get("state")
			.and_then(Value::as_u64)
			.unwrap_or(0);

		match State {
			4 => Failed = true,

			6 => Errored = true,

			5 => Skipped += 1,

			_ => {},
		}
	}

	if Errored {
		"errored"
	} else if Failed {
		"failed"
	} else if Map.is_empty() {
		"passed"
	} else if Skipped == Map.len() {
		"skipped"
	} else {
		"passed"
	}
}

/// Reads a test id from an item or result record.
fn TestIDOf(Record:&Value, Fallback:&str) -> String {
	Record
		.get("id")
		.or_else(|| Record.get("extId"))
		.or_else(|| Record.get("testId"))
		.or_else(|| Record.get("testID"))
		.and_then(Value::as_str)
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.unwrap_or_else(|| Fallback.to_string())
}

/// Reads a task id (string, number or `{ external/value/path/id }` object)
/// into its string form; empty for `null` or an unsupported shape.
fn TaskIDOf(Value:&Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Number(Number) => Number.to_string(),

		Value::Object(Object) => Object
			.get("external")
			.or_else(|| Object.get("value"))
			.or_else(|| Object.get("path"))
			.or_else(|| Object.get("id"))
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string(),

		_ => String::new(),
	}
}

/// Extracts a URI string from a string, `{ external }`, or URI components.
fn UriTextOf(Value:&Value) -> Option<String> {
	match Value {
		Value::String(Text) if !Text.is_empty() => Some(Text.clone()),

		Value::Object(Object) => {
			if let Some(External) = Object.get("external").and_then(Value::as_str)
			{
				if !External.is_empty() {
					return Some(External.to_string());
				}
			}

			if let Some(Text) = Object.get("value").and_then(Value::as_str) {
				if !Text.is_empty() {
					return Some(Text.to_string());
				}
			}

			let Scheme = Object.get("scheme").and_then(Value::as_str)?;

			let Authority = Object
				.get("authority")
				.and_then(Value::as_str)
				.unwrap_or("");

			let Path =
				Object.get("path").and_then(Value::as_str).unwrap_or("");

			if Authority.is_empty() {
				Some(format!("{}:{}", Scheme, Path))
			} else {
				Some(format!("{}://{}{}", Scheme, Authority, Path))
			}
		},

		_ => None,
	}
}

/// Converts a stored item record into the Common `TestItem` DTO.
fn TestItemOf(Record:&Value) -> Testing::DTO::TestItem {
	let ID = TestIDOf(Record, "");

	let Label = Record
		.get("label")
		.and_then(Value::as_str)
		.unwrap_or(ID.as_str())
		.to_string();

	let URI = Record
		.get("uri")
		.or_else(|| Record.get("resource"))
		.and_then(UriTextOf);

	let Children = Record
		.get("children")
		.and_then(Value::as_array)
		.map(|Array| Array.iter().map(TestItemOf).collect())
		.unwrap_or_default();

	let Description = Record
		.get("description")
		.and_then(Value::as_str)
		.map(str::to_string);

	let SortText = Record
		.get("sortText")
		.and_then(Value::as_str)
		.map(str::to_string);

	let Range = Record
		.get("range")
		.cloned()
		.filter(|Each| !Each.is_null());

	let Error = Record.get("error").and_then(|Each| {
		Each.as_str()
			.map(str::to_string)
			.or_else(|| {
				Each.get("value")
					.and_then(Value::as_str)
					.map(str::to_string)
			})
	});

	Testing::DTO::TestItem {
		Children,
		Description,
		Error,
		ID,
		Label,
		Range,
		SortText,
		URI,
	}
}

/// Whether `ControllerID` is registered through either controller registry.
fn ControllerKnown(Environment:&MountainEnvironment, ControllerID:&str) -> bool {
	let MainThreadKnown = Environment
		.ApplicationState
		.Feature
		.MainThread
		.Testing
		.Controllers
		.Contains(ControllerID);

	let ProviderKnown = {
		let StateGuard = Environment.ApplicationState.TestProviderState.read();

		StateGuard.Controllers.contains_key(ControllerID)
	};

	MainThreadKnown || ProviderKnown
}

/// Current wall-clock time in milliseconds since the Unix epoch.
fn NowMillis() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
}

/// Resolves the ext-host profile id for a provider-initiated run.
fn ResolveProfileIdentifier(
	Environment:&MountainEnvironment,
	ControllerIdentifier:&str,
	TestRunRequest:&Value,
) -> String {
	TestRunRequest
		.get("profileId")
		.or_else(|| TestRunRequest.get("profileID"))
		.or_else(|| TestRunRequest.get("profile"))
		.and_then(|Each| {
			Each.as_str()
				.or_else(|| Each.get("id").and_then(Value::as_str))
		})
		.map(str::to_string)
		.or_else(|| {
			let Prefix = format!("{}/", ControllerIdentifier);

			Environment
				.ApplicationState
				.Feature
				.MainThread
				.Testing
				.Profiles
				.Keys()
				.into_iter()
				.find_map(|Key| Key.strip_prefix(&Prefix).map(str::to_string))
		})
		.unwrap_or_default()
}

/// Maps a provider run status to the extHost `TestResultState` number.
fn TestRunStatusNumber(Status:&TestRunStatus::Enum) -> u64 {
	match Status {
		TestRunStatus::Enum::Queued => 1,

		TestRunStatus::Enum::Running => 2,

		TestRunStatus::Enum::Passed => 3,

		TestRunStatus::Enum::Failed => 4,

		TestRunStatus::Enum::Skipped => 5,

		TestRunStatus::Enum::Errored => 6,
	}
}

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

		let ControllerState = TestControllerState::Struct {
			ControllerIdentifier:ControllerID.clone(),

			IsActive:true,

			Label:Label.clone(),

			SideCarIdentifier:Some("cocoon-main".to_string()),

			SupportedTestTypes:vec![
				"unit".to_string(),
				"integration".to_string(),
			],
		};

		let mut StateGuard = self.ApplicationState.TestProviderState.write();

		StateGuard.Controllers.insert(ControllerID.clone(), ControllerState);

		drop(StateGuard);

		// Mirror into the shared MainThread testing registry so profile and
		// run-update operations keyed by the controller id see it.
		let MainThreadControllers = &self
			.ApplicationState
			.Feature
			.MainThread
			.Testing
			.Controllers;

		if !MainThreadControllers.Contains(&ControllerID) {
			MainThreadControllers.Insert(
				ControllerID.clone(),
				json!({
					"capabilities": 0,
					"controllerId": ControllerID,
					"label": Label,
				}),
			);
		}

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

		let _ = self.ApplicationHandle.emit(
			SkyEvent::Enum::TestsControllerCreated.AsStr(),
			json!({
				"capabilities": 0,
				"controllerId": ControllerID,
				"label": Label,
			}),
		);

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
			let Found = {
				let StateGuard =
					self.ApplicationState.TestProviderState.read();

				StateGuard.Controllers.get(&ControllerIdentifier).cloned()
			};

			match Found {
				Some(State) => State,

				None => {
					let FeatureController = self
						.ApplicationState
						.Feature
						.MainThread
						.Testing
						.Controllers
						.Get(&ControllerIdentifier);

					match FeatureController {
						Some(Record) => TestControllerState::Struct {
							ControllerIdentifier:ControllerIdentifier.clone(),

							IsActive:true,

							Label:Record
								.get("label")
								.and_then(Value::as_str)
								.map(str::to_string)
								.unwrap_or_else(|| {
									ControllerIdentifier.clone()
								}),

							SideCarIdentifier:Some(
								"cocoon-main".to_string(),
							),

							SupportedTestTypes:vec![
								"unit".to_string(),
								"integration".to_string(),
							],
						},

						None => {
							return Err(
								Error_Common::Enum::TestControllerNotFound {
									ControllerIdentifier:ControllerIdentifier
										.clone(),
								},
							);
						},
					}
				},
			}
		};

		// Use the numeric `test-run-<N>` key so `GetTestRuns` can recover the
		// numeric `TestRun.ID` and `EndTestRun`/`GetTestResults` find the run.
		let RunIdentifier = TestRunKey(
			self.ApplicationState
				.Feature
				.MainThread
				.Testing
				.NextRunID
				.Next() as u32,
		);

		let ProfileIdentifier = ResolveProfileIdentifier(
			self,
			&ControllerIdentifier,
			&TestRunRequest,
		);

		let Include = TestRunRequest
			.get("include")
			.or_else(|| TestRunRequest.get("testIds"))
			.cloned()
			.unwrap_or_else(|| json!([ControllerIdentifier.clone()]));

		let Exclude = TestRunRequest
			.get("exclude")
			.or_else(|| TestRunRequest.get("excludeExtIds"))
			.cloned()
			.unwrap_or_else(|| json!([]));

		let Group = TestRunRequest.get("group").cloned().unwrap_or(Value::Null);

		let PreserveFocus = TestRunRequest
			.get("preserveFocus")
			.cloned()
			.unwrap_or_else(|| json!(true));

		let Continuous = TestRunRequest
			.get("continuous")
			.and_then(Value::as_bool)
			.unwrap_or(false);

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

		// Mirror the run in the shared MainThread testing registry so the
		// ext host's `$applyTestRunUpdates` notifications (which key on the
		// run id) land on the same record and can flow back to Sky.
		self.ApplicationState
			.Feature
			.MainThread
			.Testing
			.Runs
			.Insert(
				RunIdentifier.clone(),
				json!({
					"continuous": Continuous,
					"controllerId": ControllerIdentifier,
					"exclude": Exclude,
					"group": Group,
					"include": Include,
					"phase": "RunStarted",
					"preserveFocus": PreserveFocus,
					"profileId": ProfileIdentifier,
					"results": {},
					"runId": RunIdentifier,
					"startedAt": NowMillis(),
					"status": "running",
					"tasks": {},
				}),
			);

		if let Err(Error) = self.ApplicationHandle.emit(
			SkyEvent::Enum::TestsRunStarted.AsStr(),
			json!({
				"continuous": Continuous,
				"controllerId": ControllerIdentifier,
				"exclude": Exclude,
				"id": RunIdentifier,
				"include": Include,
				"preserveFocus": PreserveFocus,
				"profileId": ProfileIdentifier,
				"runId": RunIdentifier,
				"source": "providerRunTests",
			}),
		) {
			self.ApplicationState
				.TestProviderState
				.write()
				.ActiveRuns
				.remove(&RunIdentifier);

			self.ApplicationState
				.Feature
				.MainThread
				.Testing
				.Runs
				.Remove(&RunIdentifier);

			return Err(Error_Common::Enum::IPCError {
				Description:format!(
					"Failed to emit test run started event: {}",
					Error
				),
			});
		}

		if let Err(Error) = self.ApplicationHandle.emit(
			SkyEvent::Enum::TestRunStarted.AsStr(),

			json!({ "ControllerIdentifier": ControllerIdentifier, "RunIdentifier": RunIdentifier }),
		) {
			self.ApplicationState
				.TestProviderState
				.write()
				.ActiveRuns
				.remove(&RunIdentifier);

			self.ApplicationState
				.Feature
				.MainThread
				.Testing
				.Runs
				.Remove(&RunIdentifier);

			return Err(Error_Common::Enum::IPCError {
				Description:format!(
					"Failed to emit test run started event: {}",
					Error
				),
			});
		}

		match &ControllerState.SideCarIdentifier {
			Some(SideCarIdentifier) => {
				Self::RunProxiedTests(
					self,
					SideCarIdentifier,
					&ControllerIdentifier,
					&ProfileIdentifier,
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

				let Reason = "native test controller has no runner: Mountain \
				              has no in-process test runner and the controller \
				              has no ext-host sidecar";

				self.ApplicationState
					.Feature
					.MainThread
					.Testing
					.Runs
					.Update(&RunIdentifier, |Entry| {
						if let Some(Object) = Entry.as_object_mut() {
							Object.insert(
								"status".to_string(),
								json!("skipped"),
							);

							Object.insert(
								"unsupported".to_string(),
								json!(true),
							);

							Object.insert(
								"reason".to_string(),
								json!(Reason),
							);

							Object.insert(
								"finishedAt".to_string(),
								json!(NowMillis()),
							);
						}
					});

				let _ = self.ApplicationHandle.emit(
					SkyEvent::Enum::TestsRunEnded.AsStr(),
					json!({
						"controllerId": ControllerIdentifier,
						"reason": Reason,
						"results": {},
						"runId": RunIdentifier,
						"status": "skipped",
						"unsupported": true,
					}),
				);

				self.ApplicationState
					.TestProviderState
					.write()
					.ActiveRuns
					.remove(&RunIdentifier);

				let _ = self.PublishTestRunResults(&RunIdentifier).await;

				self.RetainFinishedRunsAndDispose().await;
			},
		}

		Ok(())
	}

	/// Registers a test follow-up provider in the MainThread service registry.
	async fn RegisterTestFollowupProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.TestFollowupProviders
			.Insert(
				ProviderHandle.to_string(),
				json!({
					"handle": ProviderHandle,
					"sidecar": SideCarIdentifier,
				}),
			);

		self.ApplicationHandle
			.emit(
				SkyEvent::Enum::TestPayload.AsStr(),
				json!({
					"handle": ProviderHandle,
					"kind": "testFollowupProviderRegistered",
					"sidecar": SideCarIdentifier,
				}),
			)
			.map_err(|Error| {
				Error_Common::Enum::IPCError {
					Description:format!(
						"Failed to emit test follow-up provider event: {}",
						Error
					),
				}
			})?;

		Ok(())
	}

	/// Creates a numeric-handle test run for `ControllerID`.
	async fn CreateTestRun(
		&self,

		ControllerID:String,

		Request:Value,
	) -> Result<u32, Error_Common::Enum> {
		if !ControllerKnown(self, &ControllerID) {
			return Err(Error_Common::Enum::TestControllerNotFound {
				ControllerIdentifier:ControllerID,
			});
		}

		let State = &self.ApplicationState.Feature.MainThread.Testing;

		let RunID = State.NextRunID.Next() as u32;

		let RunKey = TestRunKey(RunID);

		let ProfileID = Request
			.get("profileId")
			.or_else(|| Request.get("profileID"))
			.or_else(|| Request.get("profile"))
			.and_then(|Each| {
				Each.as_str()
					.or_else(|| Each.get("id").and_then(Value::as_str))
			})
			.unwrap_or("")
			.to_string();

		let IsDebug = Request
			.get("isDebug")
			.and_then(Value::as_bool)
			.unwrap_or(false);

		let Exclude =
			Request.get("exclude").cloned().unwrap_or_else(|| json!([]));

		let Include = Request.get("include").cloned().unwrap_or(Value::Null);

		let StartedAt = std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|Duration| Duration.as_millis() as u64)
			.unwrap_or(0);

		State.Runs.Insert(
			RunKey.clone(),
			json!({
				"controllerId": ControllerID,
				"exclude": Exclude,
				"include": Include,
				"isDebug": IsDebug,
				"phase": "RunStarted",
				"profileId": ProfileID,
				"results": {},
				"runId": RunKey,
				"startedAt": StartedAt,
				"status": "queued",
				"tasks": {},
			}),
		);

		if let Err(Error) = self.ApplicationHandle.emit(
			SkyEvent::Enum::TestsRunStarted.AsStr(),
			json!({
				"controllerId": ControllerID,
				"isDebug": IsDebug,
				"profileId": ProfileID,
				"runId": RunKey,
			}),
		) {
			State.Runs.Remove(&RunKey);

			return Err(Error_Common::Enum::IPCError {
				Description:format!(
					"Failed to emit test run started event: {}",
					Error
				),
			});
		}

		Ok(RunID)
	}

	/// Ends the numeric-handle test run identified by `RunID`.
	async fn EndTestRun(&self, RunID:u32) -> Result<(), Error_Common::Enum> {
		let RunKey = TestRunKey(RunID);

		let State = &self.ApplicationState.Feature.MainThread.Testing;

		let Some(Run) = State.Runs.Get(&RunKey) else {
			return Err(Error_Common::Enum::TestRunNotFound {
				RunIdentifier:RunKey,
			});
		};

		let ControllerID = Run
			.get("controllerId")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		let Results = Run.get("results").cloned().unwrap_or_else(|| json!({}));

		let Status = RunStatusFromResults(&Results);

		State.Runs.Update(&RunKey, |Entry| {
			if let Some(Object) = Entry.as_object_mut() {
				Object.insert(
					"status".to_string(),
					Value::String(Status.to_string()),
				);

				Object.insert(
					"finishedAt".to_string(),
					json!(std::time::SystemTime::now()
						.duration_since(std::time::UNIX_EPOCH)
						.map(|Duration| Duration.as_millis() as u64)
						.unwrap_or(0)),
				);
			}
		});

		let EmitResult = self.ApplicationHandle.emit(
			SkyEvent::Enum::TestsRunEnded.AsStr(),
			json!({
				"controllerId": ControllerID,
				"results": Results,
				"runId": RunKey,
				"status": Status,
			}),
		);

		let Emitted = EmitResult.map_err(|Error| Error_Common::Enum::IPCError {
			Description:format!("Failed to emit test run ended event: {}", Error),
		});

		self.ApplicationState
			.TestProviderState
			.write()
			.ActiveRuns
			.remove(&RunKey);

		let _ = self.PublishTestRunResults(&RunKey).await;

		self.RetainFinishedRunsAndDispose().await;

		Emitted?;

		Ok(())
	}

	/// Publishes per-test results for the numeric-handle run `RunID`.
	async fn PublishTestResults(
		&self,

		RunID:u32,

		Results:Vec<Value>,
	) -> Result<(), Error_Common::Enum> {
		let RunKey = TestRunKey(RunID);

		let State = &self.ApplicationState.Feature.MainThread.Testing;

		let Some(Run) = State.Runs.Get(&RunKey) else {
			return Err(Error_Common::Enum::TestRunNotFound {
				RunIdentifier:RunKey,
			});
		};

		let ControllerID = Run
			.get("controllerId")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		let mut Records:Vec<(String, Value)> = Vec::new();

		let mut Updates:Vec<Value> = Vec::new();

		for (Index, Result) in Results.iter().enumerate() {
			let TestID = TestIDOf(Result, &format!("result-{}", Index));

			let mut Record = Result.clone();

			if let Some(Object) = Record.as_object_mut() {
				Object.insert("testId".to_string(), json!(TestID));

				Object.insert("taskId".to_string(), json!("run"));
			}

			Records.push((TestID, Record));
		}

		State.Runs.UpdateEntry(&RunKey, |Run| {
			let ResultsMap = Run
				.entry("results".to_string())
				.or_insert_with(|| json!({}));

			if let Some(Object) = ResultsMap.as_object_mut() {
				for (TestID, Record) in &Records {
					Object.insert(TestID.clone(), Record.clone());
				}
			}
		});

		for (TestID, Record) in &Records {
			let StateValue =
				Record.get("state").and_then(Value::as_u64).unwrap_or(0);

			let Label = Record
				.get("name")
				.or_else(|| Record.get("fullName"))
				.or_else(|| Record.get("label"))
				.and_then(Value::as_str)
				.unwrap_or(TestID.as_str())
				.to_string();

			Updates.push(json!({
				"tests": [{
					"extId": TestID,
					"label": Label,
					"range": null,
					"tags": [],
				}],
				"type": "tests",
			}));

			Updates.push(json!({
				"duration": Record.get("duration").cloned().unwrap_or(Value::Null),
				"state": StateValue,
				"taskId": "run",
				"testId": TestID,
				"type": "state",
			}));

			self.ApplicationHandle
				.emit(
					SkyEvent::Enum::TestsResult.AsStr(),
					json!({
						"controllerId": ControllerID,
						"duration": Record.get("duration").cloned().unwrap_or(Value::Null),
						"message": Record.get("message").cloned().unwrap_or(Value::Null),
						"runId": RunKey,
						"state": StateValue,
						"stateName": ResultStateName(StateValue),
						"taskId": "run",
						"testId": TestID,
					}),
				)
				.map_err(|Error| {
					Error_Common::Enum::IPCError {
						Description:format!(
							"Failed to emit test result event: {}",
							Error
						),
					}
				})?;
		}

		if !Updates.is_empty() {
			let _ = self.ApplicationHandle.emit(
				"sky://tests/run-updated",
				json!({
					"controllerId": ControllerID,
					"runId": RunKey,
					"updates": Updates,
				}),
			);
		}

		Ok(())
	}

	/// Replaces/merges the test items reported by `ControllerID`.
	async fn UpdateTestItems(
		&self,

		ControllerID:String,

		Items:Vec<Value>,
	) -> Result<(), Error_Common::Enum> {
		if !ControllerKnown(self, &ControllerID) {
			return Err(Error_Common::Enum::TestControllerNotFound {
				ControllerIdentifier:ControllerID,
			});
		}

		let State = &self.ApplicationState.Feature.MainThread.Testing;

		let mut Count = 0usize;

		for (Index, Item) in Items.iter().enumerate() {
			let TestID = TestIDOf(Item, &format!("item-{}", Index));

			let mut Stored = Item.clone();

			if let Some(Object) = Stored.as_object_mut() {
				Object.insert("controllerId".to_string(), json!(ControllerID));
			}

			State.Items.Insert(TestID, Stored);

			Count += 1;
		}

		self.ApplicationHandle
			.emit(
				SkyEvent::Enum::TestPayload.AsStr(),
				json!({
					"controllerId": ControllerID,
					"count": Count,
					"kind": "testItemsUpdated",
				}),
			)
			.map_err(|Error| {
				Error_Common::Enum::IPCError {
					Description:format!(
						"Failed to emit test items update event: {}",
						Error
					),
				}
			})?;

		Ok(())
	}

	/// Returns the stored test runs and per-test results.
	async fn GetTestResults(&self) -> Result<Value, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Testing;

		let RunIDs = State.Runs.Keys();

		let mut Runs = serde_json::Map::new();

		let mut Results:Vec<Value> = Vec::new();

		for RunID in RunIDs {
			let Some(Run) = State.Runs.Get(&RunID) else {
				continue;
			};

			let ControllerID = Run
				.get("controllerId")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			if let Some(ResultsMap) =
				Run.get("results").and_then(Value::as_object)
			{
				for (TestID, Result) in ResultsMap {
					let mut Entry = Result.clone();

					if let Some(Object) = Entry.as_object_mut() {
						Object.insert(
							"controllerId".to_string(),
							json!(ControllerID),
						);

						Object.insert("runId".to_string(), json!(RunID));

						Object.entry("testId".to_string())
							.or_insert_with(|| json!(TestID));
					}

					Results.push(Entry);
				}
			}

			Runs.insert(RunID, Run);
		}

		let ProviderRuns:Vec<Value> = {
			let StateGuard = self.ApplicationState.TestProviderState.read();

			StateGuard
				.ActiveRuns
				.iter()
				.map(|(RunID, Run)| {
					let Results:Vec<Value> = Run
						.Results
						.values()
						.filter_map(|Each| serde_json::to_value(Each).ok())
						.collect();

					json!({
						"controllerId": Run.ControllerIdentifier,
						"results": Results,
						"runId": RunID,
						"status": Run.Status,
					})
				})
				.collect()
		};

		Ok(json!({
			"providerRuns": ProviderRuns,
			"results": Results,
			"runs": Value::Object(Runs),
		}))
	}

	/// Returns every test item reported by `ControllerID`.
	async fn GetTestItems(
		&self,

		ControllerID:String,
	) -> Result<Vec<Testing::DTO::TestItem>, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Testing;

		let mut Items:Vec<Testing::DTO::TestItem> = Vec::new();

		for Key in State.Items.Keys() {
			let Some(Stored) = State.Items.Get(&Key) else {
				continue;
			};

			let Belongs = Stored
				.get("controllerId")
				.and_then(Value::as_str)
				.map(|Owner| Owner == ControllerID.as_str())
				.unwrap_or(false);

			if Belongs {
				Items.push(TestItemOf(&Stored));
			}
		}

		if Items.is_empty() && !ControllerKnown(self, &ControllerID) {
			return Err(Error_Common::Enum::TestControllerNotFound {
				ControllerIdentifier:ControllerID,
			});
		}

		Ok(Items)
	}

	/// Reverse-calls Cocoon `test.refreshTests` for `ControllerID` and emits a
	/// refresh payload for Sky.
	async fn RefreshTestController(
		&self,

		ControllerID:String,
	) -> Result<(), Error_Common::Enum> {
		if !ControllerKnown(self, &ControllerID) {
			return Err(Error_Common::Enum::TestControllerNotFound {
				ControllerIdentifier:ControllerID,
			});
		}

		// Resolve the owning sidecar from the provider registry; a controller
		// known only through the MainThread registry is ext-host backed.
		let SideCar = {
			let StateGuard = self.ApplicationState.TestProviderState.read();

			match StateGuard.Controllers.get(&ControllerID) {
				Some(Controller) => Controller.SideCarIdentifier.clone(),

				None => Some("cocoon-main".to_string()),
			}
		};

		// Record the refresh request in the shared MainThread testing
		// registry so `GetTestResults`/Sky can observe the reverse state.
		let MainThreadControllers = &self
			.ApplicationState
			.Feature
			.MainThread
			.Testing
			.Controllers;

		if MainThreadControllers.Contains(&ControllerID) {
			MainThreadControllers.UpdateEntry(&ControllerID, |Controller| {
				Controller.insert(
					"refreshStatus".to_string(),
					json!("refreshing"),
				);

				Controller.insert(
					"refreshRequestedAt".to_string(),
					json!(NowMillis()),
				);
			});
		}

		// A controller without a sidecar is native and has no runner/refresh
		// handler: record and announce the explicit unsupported state instead
		// of pretending a refresh ran.
		if SideCar.is_none() {
			if MainThreadControllers.Contains(&ControllerID) {
				MainThreadControllers.UpdateEntry(
					&ControllerID,
					|Controller| {
						Controller.insert(
							"refreshStatus".to_string(),
							json!("unsupported"),
						);

						Controller.insert(
							"refreshFinishedAt".to_string(),
							json!(NowMillis()),
						);
					},
				);
			}

			self.ApplicationHandle
				.emit(
					SkyEvent::Enum::TestPayload.AsStr(),
					json!({
						"controllerId": ControllerID,
						"kind": "refreshTestController",
						"reason": "native test controller has no runner to refresh",
						"status": "unsupported",
					}),
				)
				.map_err(|Error| Error_Common::Enum::IPCError {
					Description:format!(
						"Failed to emit test controller refresh event: {}",
						Error
					),
				})?;

			return Ok(());
		}

		let SideCar = SideCar.unwrap_or_default();

		let Refreshed = crate::Vine::Client::SendRequest::Fn(
			&SideCar,
			"test.refreshTests".to_string(),
			json!({ "controllerId": ControllerID }),
			30_000,
		)
		.await;

		if let Err(Error) = Refreshed {
			if MainThreadControllers.Contains(&ControllerID) {
				MainThreadControllers.UpdateEntry(
					&ControllerID,
					|Controller| {
						Controller.insert(
							"refreshStatus".to_string(),
							json!("failed"),
						);

						Controller.insert(
							"lastRefreshError".to_string(),
							json!(format!("{:?}", Error)),
						);

						Controller.insert(
							"refreshFinishedAt".to_string(),
							json!(NowMillis()),
						);
					},
				);
			}

			let Description = format!(
				"Failed to refresh test controller '{}': {}",
				ControllerID, Error
			);

			let _ = self.ApplicationHandle.emit(
				SkyEvent::Enum::TestPayload.AsStr(),
				json!({
					"controllerId": ControllerID,
					"error": Description,
					"kind": "refreshTestController",
					"status": "failed",
				}),
			);

			return Err(Error_Common::Enum::IPCError { Description });
		}

		if MainThreadControllers.Contains(&ControllerID) {
			MainThreadControllers.UpdateEntry(&ControllerID, |Controller| {
				Controller.insert(
					"refreshStatus".to_string(),
					json!("completed"),
				);

				Controller.insert(
					"lastRefreshedAt".to_string(),
					json!(NowMillis()),
				);

				Controller.insert(
					"refreshFinishedAt".to_string(),
					json!(NowMillis()),
				);

				let Count = Controller
					.get("refreshCount")
					.and_then(Value::as_u64)
					.unwrap_or(0)
					+ 1;

				Controller.insert("refreshCount".to_string(), json!(Count));
			});
		}

		self.ApplicationHandle
			.emit(
				SkyEvent::Enum::TestPayload.AsStr(),
				json!({
					"controllerId": ControllerID,
					"kind": "refreshTestController",
					"status": "completed",
				}),
			)
			.map_err(|Error| {
				Error_Common::Enum::IPCError {
					Description:format!(
						"Failed to emit test controller refresh event: {}",
						Error
					),
				}
			})?;

		Ok(())
	}

	/// Returns the numeric-handle runs stored in the MainThread testing state.
	async fn GetTestRuns(
		&self,
	) -> Result<Vec<Testing::DTO::TestRun>, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Testing;

		let mut Runs:Vec<Testing::DTO::TestRun> = Vec::new();

		for Key in State.Runs.Keys() {
			let Some(Run) = State.Runs.Get(&Key) else {
				continue;
			};

			let RunID = Key
				.strip_prefix("test-run-")
				.and_then(|Text| Text.parse::<u32>().ok())
				.unwrap_or(0);

			let ControllerID = Run
				.get("controllerId")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			let Name = Run
				.get("name")
				.or_else(|| Run.get("label"))
				.and_then(Value::as_str)
				.map(str::to_string);

			let IsDebug = Run
				.get("isDebug")
				.and_then(Value::as_bool)
				.unwrap_or(false);

			let Status =
				Run.get("status").and_then(Value::as_str).unwrap_or("");

			let Completed = Run.get("finishedAt").is_some()
				|| matches!(Status, "passed" | "failed" | "skipped" | "errored");

			Runs.push(Testing::DTO::TestRun {
				Completed,
				ControllerID,
				ID:RunID,
				IsDebug,
				Name,
			});
		}

		Runs.sort_by_key(|Run| Run.ID);

		Ok(Runs)
	}

	/// Subscribes to test-item changes.
	async fn OnDidChangeTestItems(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"tests.onDidChangeTestItems",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to test-run creation.
	async fn OnDidCreateTestRun(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"tests.onDidCreateTestRun",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to test-run completion.
	async fn OnDidEndTestRun(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"tests.onDidEndTestRun",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to test-result changes.
	async fn OnDidChangeTestResults(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"tests.onDidChangeTestResults",
			ListenerHandle,
		);

		Ok(())
	}
}

impl MountainEnvironment {
	/// Resolves the sidecar that owns the controller/run named by a testing
	/// callback payload, falling back to `cocoon-main`.
	fn TestingSideCarFor(&self, Method:&str, Parameters:&Value) -> String {
		let State = &self.ApplicationState.Feature.MainThread.Testing;

		let ControllerID = match Method {
			"publishTestResults" => Parameters
				.get(0)
				.and_then(|Serialized| {
					Serialized
						.get("request")
						.and_then(|Request| Request.get("targets"))
						.and_then(Value::as_array)
						.and_then(|Targets| Targets.first())
						.and_then(|Target| Target.get("controllerId"))
						.or_else(|| Serialized.get("controllerId"))
				})
				.and_then(Value::as_str)
				.map(str::to_string),

			"disposeRun" | "cancelExtensionTestRun" => Parameters
				.get(0)
				.and_then(Value::as_str)
				.and_then(|RunID| State.Runs.Get(RunID))
				.and_then(|Run| {
					Run.get("controllerId")
						.and_then(Value::as_str)
						.map(str::to_string)
				}),

			_ => None,
		};

		if let Some(ControllerID) = ControllerID {
			let StateGuard = self.ApplicationState.TestProviderState.read();

			if let Some(Controller) = StateGuard.Controllers.get(&ControllerID) {
				if let Some(SideCar) = Controller.SideCarIdentifier.as_deref() {
					if !SideCar.is_empty() {
						return SideCar.to_string();
					}
				}
			}
		}

		"cocoon-main".to_string()
	}

	/// Sends one fire-and-forget `ExtHostTesting$<Method>` notification to the
	/// extension host, returning whether the frame was accepted by the
	/// transport; failures are logged at warn level and swallowed.
	pub(crate) async fn SendTestingNotification(
		&self,
		Method:&str,
		Parameters:Value,
	) -> bool {
		let IPCProvider:Arc<dyn Common::IPC::Provider::Trait> = self.Require();

		let SideCar = self.TestingSideCarFor(Method, &Parameters);

		let Sent = match Method {
			"publishTestResults" => IPCProvider
				.SendNotificationToSideCar(
					SideCar.clone(),
					"ExtHostTesting$publishTestResults".to_string(),
					Parameters,
				)
				.await
				.is_ok(),

			"disposeRun" => IPCProvider
				.SendNotificationToSideCar(
					SideCar.clone(),
					"ExtHostTesting$disposeRun".to_string(),
					Parameters,
				)
				.await
				.is_ok(),

			"setDefaultRunProfiles" => IPCProvider
				.SendNotificationToSideCar(
					SideCar.clone(),
					"ExtHostTesting$setDefaultRunProfiles".to_string(),
					Parameters,
				)
				.await
				.is_ok(),

			"acceptDiff" => IPCProvider
				.SendNotificationToSideCar(
					SideCar.clone(),
					"ExtHostTesting$acceptDiff".to_string(),
					Parameters,
				)
				.await
				.is_ok(),

			"cancelExtensionTestRun" => IPCProvider
				.SendNotificationToSideCar(
					SideCar.clone(),
					"ExtHostTesting$cancelExtensionTestRun".to_string(),
					Parameters,
				)
				.await
				.is_ok(),

			Other => {
				dev_log!(
					"extensions",
					"warn: [TestProvider] unknown ExtHostTesting callback '{}'",
					Other
				);

				false
			},
		};

		if !Sent {
			dev_log!(
				"extensions",
				"warn: [TestProvider] ExtHostTesting callback '{}' failed to send",
				Method
			);
		}

		Sent
	}

	/// Builds the vanilla `ISerializedTestResults` shape from the real stored
	/// run record and test-item registry so the extension host's
	/// `$publishTestResults` sees actual results, including the stored
	/// per-task/per-test messages, per-task output buffers and per-task
	/// `hasCoverage` flags.
	pub(crate) fn SerializeTestRun(&self, RunID:&str, Run:&Value) -> Value {
		let State = &self.ApplicationState.Feature.MainThread.Testing;

		let ControllerID = Run
			.get("controllerId")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		let ResultsMap = Run.get("results").and_then(Value::as_object);

		let mut TaskIDs:Vec<String> = Vec::new();

		if let Some(Tasks) = Run.get("tasks").and_then(Value::as_object) {
			for (Key, Task) in Tasks {
				let TaskID = Task
					.get("id")
					.and_then(Value::as_str)
					.filter(|Text| !Text.is_empty())
					.unwrap_or(Key.as_str())
					.to_string();

				if !TaskIDs.contains(&TaskID) {
					TaskIDs.push(TaskID);
				}
			}
		}

		if let Some(Map) = ResultsMap {
			for Result in Map.values() {
				let TaskID = Result
					.get("taskId")
					.and_then(Value::as_str)
					.filter(|Text| !Text.is_empty())
					.unwrap_or("run")
					.to_string();

				if !TaskIDs.contains(&TaskID) {
					TaskIDs.push(TaskID);
				}
			}
		}

		if TaskIDs.is_empty() {
			TaskIDs.push("run".to_string());
		}

		// Per-task coverage: `$appendCoverage(runId, taskId, coverage)` stores
		// `{ coverage, taskId }` entries; a task has coverage when at least one
		// stored entry names it (vanilla `hasCoverage: !!t.coverage.get()`).
		let mut CoveredTasks:std::collections::HashSet<String> =
			std::collections::HashSet::new();

		if let Some(Entries) = State
			.Coverage
			.Get(RunID)
			.and_then(|Coverage| Coverage.as_array().cloned())
		{
			for Entry in &Entries {
				let TaskID = Entry
					.get("taskId")
					.map(TaskIDOf)
					.unwrap_or_default();

				let TaskID = if TaskID.is_empty() {
					"run".to_string()
				} else {
					TaskID
				};

				CoveredTasks.insert(TaskID);
			}
		}

		// Real output buffers per task from `$appendOutputToRun` /
		// `applyTestRunUpdates` output entries.
		let mut OutputIndex:std::collections::HashMap<String, Vec<Value>> =
			std::collections::HashMap::new();

		if let Some(Entries) = State
			.Outputs
			.Get(RunID)
			.and_then(|Outputs| Outputs.as_array().cloned())
		{
			for Entry in Entries {
				let TaskID = Entry
					.get("taskId")
					.map(TaskIDOf)
					.unwrap_or_default();

				let TaskID = if TaskID.is_empty() {
					"run".to_string()
				} else {
					TaskID
				};

				OutputIndex.entry(TaskID).or_default().push(json!({
					"location": Entry.get("location").cloned().unwrap_or(Value::Null),
					"output": Entry.get("output").cloned().unwrap_or(Value::Null),
					"testId": Entry.get("testId").cloned().unwrap_or(Value::Null),
				}));
			}
		}

		// Real per-test messages per task from `$appendTestMessagesInRun` /
		// `applyTestRunUpdates` message entries, keyed by `(taskId, testId)`.
		let mut MessageIndex:std::collections::HashMap<
			(String, String),
			Vec<Value>,
		> = std::collections::HashMap::new();

		if let Some(Entries) = State
			.Messages
			.Get(RunID)
			.and_then(|Messages| Messages.as_array().cloned())
		{
			for Entry in Entries {
				let TaskID = Entry
					.get("taskId")
					.map(TaskIDOf)
					.unwrap_or_default();

				let TaskID = if TaskID.is_empty() {
					"run".to_string()
				} else {
					TaskID
				};

				let TestID = Entry
					.get("testId")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let Some(List) = Entry.get("messages").and_then(Value::as_array)
				else {
					continue;
				};

				if TestID.is_empty() {
					continue;
				}

				MessageIndex
					.entry((TaskID, TestID))
					.or_default()
					.extend(List.iter().cloned());
			}
		}

		// A finished task is removed from `Run.tasks` by
		// `finishedTestRunTask`, but its coverage/output/messages remain
		// stored under the task id; keep a serialized task row for those ids
		// so their per-task data is not dropped.
		for TaskID in CoveredTasks.iter() {
			if !TaskIDs.contains(TaskID) {
				TaskIDs.push(TaskID.clone());
			}
		}

		for TaskID in OutputIndex.keys() {
			if !TaskIDs.contains(TaskID) {
				TaskIDs.push(TaskID.clone());
			}
		}

		for (TaskID, _) in MessageIndex.keys() {
			if !TaskIDs.contains(TaskID) {
				TaskIDs.push(TaskID.clone());
			}
		}

		let Tasks:Vec<Value> = TaskIDs
			.iter()
			.map(|TaskID| {
				let Stored = Run
					.get("tasks")
					.and_then(|Tasks| Tasks.get(TaskID.as_str()))
					.cloned()
					.unwrap_or(Value::Null);

				json!({
					"ctrlId": ControllerID,
					"hasCoverage": CoveredTasks.contains(TaskID.as_str()),
					"id": TaskID,
					"name": Stored
						.get("name")
						.and_then(Value::as_str)
						.unwrap_or(TaskID.as_str()),
					"output": OutputIndex
						.get(TaskID)
						.cloned()
						.unwrap_or_default(),
				})
			})
			.collect();

		let mut Items:Vec<Value> = Vec::new();

		if let Some(Map) = ResultsMap {
			for (TestID, Result) in Map {
				let StateValue = Result
					.get("state")
					.and_then(Value::as_u64)
					.unwrap_or(0);

				let ResultTaskID = Result
					.get("taskId")
					.and_then(Value::as_str)
					.filter(|Text| !Text.is_empty())
					.unwrap_or("run")
					.to_string();

				let TaskStates:Vec<Value> = TaskIDs
					.iter()
					.map(|TaskID| {
						let TaskMessages = MessageIndex
							.get(&(TaskID.clone(), TestID.clone()))
							.cloned()
							.unwrap_or_default();

						if *TaskID == ResultTaskID {
							json!({
								"duration": Result
									.get("duration")
									.cloned()
									.unwrap_or(Value::Null),
								"messages": TaskMessages,
								"state": StateValue,
							})
						} else {
							json!({
								"duration": Value::Null,
								"messages": TaskMessages,
								"state": 0,
							})
						}
					})
					.collect();

				let StoredItem = State.Items.Get(TestID).unwrap_or(Value::Null);

				let Label = StoredItem
					.get("label")
					.and_then(Value::as_str)
					.or_else(|| Result.get("label").and_then(Value::as_str))
					.or_else(|| Result.get("name").and_then(Value::as_str))
					.or_else(|| Result.get("fullName").and_then(Value::as_str))
					.unwrap_or(TestID.as_str())
					.to_string();

				Items.push(json!({
					"computedState": StateValue,
					"expand": 0,
					"item": {
						"busy": StoredItem
							.get("busy")
							.and_then(Value::as_bool)
							.unwrap_or(false),
						"children": Value::Null,
						"description": StoredItem
							.get("description")
							.cloned()
							.unwrap_or(Value::Null),
						"error": StoredItem
							.get("error")
							.cloned()
							.unwrap_or(Value::Null),
						"extId": TestID,
						"label": Label,
						"range": StoredItem
							.get("range")
							.cloned()
							.unwrap_or(Value::Null),
						"sortText": StoredItem
							.get("sortText")
							.cloned()
							.unwrap_or(Value::Null),
						"tags": StoredItem
							.get("tags")
							.cloned()
							.unwrap_or_else(|| json!([])),
						"uri": StoredItem
							.get("uri")
							.or_else(|| StoredItem.get("resource"))
							.cloned()
							.unwrap_or(Value::Null),
					},
					"ownComputedState": StateValue,
					"tasks": TaskStates,
				}));
			}
		}

		let CompletedAt = Run
			.get("finishedAt")
			.and_then(Value::as_u64)
			.unwrap_or(0);

		let Request = Run.get("request").cloned().unwrap_or_else(|| {
			let Include = Run.get("include").cloned().unwrap_or_else(|| json!([]));

			let Exclude = Run.get("exclude").cloned().unwrap_or_else(|| json!([]));

			json!({
				"exclude": Exclude,
				"preserveFocus": Run
					.get("preserveFocus")
					.cloned()
					.unwrap_or_else(|| json!(true)),
				"targets": [{
					"controllerId": ControllerID,
					"excludeExtIds": Exclude,
					"profileId": Run
						.get("profileId")
						.cloned()
						.unwrap_or_else(|| json!("")),
					"testIds": Include,
				}],
			})
		});

		json!({
			"completedAt": CompletedAt,
			"id": RunID,
			"items": Items,
			"name": Run
				.get("name")
				.or_else(|| Run.get("label"))
				.and_then(Value::as_str)
				.unwrap_or("Test run"),
			"request": Request,
			"tasks": Tasks,
		})
	}

	/// Publishes a terminal run's real result state to the extension host
	/// (`ExtHostTesting.$publishTestResults`) once and moves the run to the
	/// `ResultsPublished` phase. Returns whether a publish was sent.
	pub(crate) async fn PublishTestRunResults(&self, RunID:&str) -> bool {
		let State = &self.ApplicationState.Feature.MainThread.Testing;

		let Some(Run) = State.Runs.Get(RunID) else {
			return false;
		};

		let Phase = Run.get("phase").and_then(Value::as_str).unwrap_or("");

		if Phase == "ResultsPublished" || Phase == "RunDisposed" {
			return false;
		}

		let Status = Run.get("status").and_then(Value::as_str).unwrap_or("");

		let Terminal = Run.get("finishedAt").is_some()
			|| matches!(
				Status,
				"passed" | "failed" | "skipped" | "errored" | "cancelled"
			);

		if !Terminal {
			return false;
		}

		let Serialized = self.SerializeTestRun(RunID, &Run);

		let Sent = self
			.SendTestingNotification("publishTestResults", json!([Serialized]))
			.await;

		if Sent {
			State.Runs.UpdateEntry(RunID, |Entry| {
				Entry.insert("phase".to_string(), json!("ResultsPublished"));

				Entry.insert("resultsPublishedAt".to_string(), json!(NowMillis()));
			});
		}

		Sent
	}

	/// Sends `ExtHostTesting.$disposeRun` for a removed run and marks a
	/// retained record `RunDisposed`.
	pub(crate) async fn DisposeTestRun(&self, RunID:&str) {
		let Sent = self
			.SendTestingNotification("disposeRun", json!([RunID]))
			.await;

		if !Sent {
			return;
		}

		let State = &self.ApplicationState.Feature.MainThread.Testing;

		if State.Runs.Contains(RunID) {
			State.Runs.UpdateEntry(RunID, |Entry| {
				Entry.insert("phase".to_string(), json!("RunDisposed"));

				Entry.insert("disposedAt".to_string(), json!(NowMillis()));
			});
		}
	}

	/// Retains the most recent finished runs and tells the extension host to
	/// dispose every pruned run (`ExtHostTesting.$disposeRun`).
	pub(crate) async fn RetainFinishedRunsAndDispose(&self) {
		let State = &self.ApplicationState.Feature.MainThread.Testing;

		let Before = State.Runs.Keys();

		State.RetainFinishedRuns();

		let After = State.Runs.Keys();

		for RunID in Before {
			if !After.contains(&RunID) {
				self.DisposeTestRun(&RunID).await;
			}
		}
	}

	/// Builds the vanilla default-profile map (`controllerId -> profileId[]`)
	/// from the published profiles marked `isDefault`.
	pub(crate) fn DefaultRunProfiles(&self) -> Value {
		let State = &self.ApplicationState.Feature.MainThread.Testing;

		let mut Profiles:serde_json::Map<String, Value> =
			serde_json::Map::new();

		for Key in State.Profiles.Keys() {
			let Some(Profile) = State.Profiles.Get(&Key) else {
				continue;
			};

			if !Profile
				.get("isDefault")
				.and_then(Value::as_bool)
				.unwrap_or(false)
			{
				continue;
			}

			let ControllerID = Profile
				.get("controllerId")
				.and_then(Value::as_str)
				.map(str::to_string)
				.or_else(|| {
					Key.split_once('/')
						.map(|(Controller, _)| Controller.to_string())
				})
				.unwrap_or_default();

			let ProfileID = Profile
				.get("profileId")
				.and_then(Value::as_str)
				.map(str::to_string)
				.or_else(|| {
					Key.split_once('/')
						.map(|(_, Profile)| Profile.to_string())
				})
				.unwrap_or_default();

			if ControllerID.is_empty() || ProfileID.is_empty() {
				continue;
			}

			let Entry = Profiles
				.entry(ControllerID)
				.or_insert_with(|| Value::Array(Vec::new()));

			if let Value::Array(List) = Entry {
				if !List
					.iter()
					.any(|Each| Each.as_str() == Some(ProfileID.as_str()))
				{
					List.push(json!(ProfileID));
				}
			}
		}

		Value::Object(Profiles)
	}

	/// Sends the current default-profile map to the extension host
	/// (`ExtHostTesting.$setDefaultRunProfiles`).
	pub(crate) async fn PublishDefaultRunProfiles(&self) {
		let Profiles = self.DefaultRunProfiles();

		let _ = self
			.SendTestingNotification("setDefaultRunProfiles", json!([Profiles]))
			.await;
	}

	/// Merges parsed provider results into the shared MainThread testing run so
	/// the stored results and the run status reflect error envelopes as well as
	/// the ext-host's streamed `applyTestRunUpdates` records.
	fn StoreMainThreadResults(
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
					Object.insert(Result.TestIdentifier.clone(), Record.clone());
				}
			});
		}
	}

	/// Runs a registered test run through the sidecar and stores its results.
	///
	/// # Errors
	///
	/// Returns `IPCError` when the Cocoon reverse-RPC fails; result-parse and
	/// status-update failures are logged and swallowed.
	async fn RunProxiedTests(
		&self,

		SideCarIdentifier:&str,

		ControllerIdentifier:&str,

		ProfileIdentifier:&str,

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

		let Include = TestRunRequest
			.get("include")
			.or_else(|| TestRunRequest.get("testIds"))
			.cloned()
			.unwrap_or_else(|| json!([ControllerIdentifier]));

		let Exclude = TestRunRequest
			.get("exclude")
			.or_else(|| TestRunRequest.get("excludeExtIds"))
			.cloned()
			.unwrap_or_else(|| json!([]));

		// The vanilla reverse bridge (`RunControllerTestsOf`) reads
		// `include`/`exclude` from `TestRunRequest`, so normalize the provider
		// request into that shape while keeping the run id stable.
		let HostRequest = json!({
			"controllerId": ControllerIdentifier,
			"exclude": Exclude,
			"include": Include,
			"profileId": ProfileIdentifier,
		});

		let RPCParams = json!({
			"ControllerIdentifier": ControllerIdentifier,
			"ProfileIdentifier": ProfileIdentifier,
			"RunIdentifier": RunIdentifier,
			"TestRunRequest": HostRequest,
		});

		let IPCProvider:Arc<dyn Common::IPC::Provider::Trait> =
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
			let HasResults = self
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
				.unwrap_or(false);

			if HasResults {
				break;
			}

			tokio::time::sleep(std::time::Duration::from_millis(25)).await;
		}

		let mut ParseFailed = false;

		match &Response {
			Ok(ResponseValue) => {
				match serde_json::from_value::<Vec<TestResult::Struct>>(
					ResponseValue.clone(),
				) {
					Ok(Results) => {
						let _ = Self::StoreTestResults(
							self,
							RunIdentifier,
							Results.clone(),
						)
						.await;

						Self::StoreMainThreadResults(
							self,
							RunIdentifier,
							&Results,
						);

						if !Results.is_empty() {
							let mut Updates:Vec<Value> =
								Vec::new();

							for Result in &Results {
								let StateValue =
									TestRunStatusNumber(
										&Result.Status,
									);

								let Label = if Result
									.FullName
									.is_empty()
								{
									Result.TestIdentifier
										.clone()
								} else {
									Result.FullName.clone()
								};

								Updates.push(json!({
									"tests": [{
										"extId": Result.TestIdentifier,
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
									"testId": Result.TestIdentifier,
									"type": "state",
								}));
							}

							let _ =
								self.ApplicationHandle.emit(
									"sky://tests/run-updated",
									json!({
										"controllerId": ControllerIdentifier,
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
			let State = &self.ApplicationState.Feature.MainThread.Testing;

			let Run = State.Runs.Get(RunIdentifier);

			let Controller = Run
				.as_ref()
				.and_then(|Each| Each.get("controllerId"))
				.and_then(Value::as_str)
				.unwrap_or(ControllerIdentifier)
				.to_string();

			let Results = Run
				.as_ref()
				.and_then(|Each| Each.get("results"))
				.cloned()
				.unwrap_or_else(|| json!({}));

			(Controller, Results)
		};

		let StatusName = if Response.is_err() || ParseFailed {
			"errored"
		} else {
			RunStatusFromResults(&Results)
		};

		let FinalStatus = match StatusName {
			"errored" => TestRunStatus::Enum::Errored,

			"failed" => TestRunStatus::Enum::Failed,

			"skipped" => TestRunStatus::Enum::Skipped,

			_ => TestRunStatus::Enum::Passed,
		};

		let _ = Self::UpdateRunStatus(self, RunIdentifier, FinalStatus).await;

		self.ApplicationState
			.Feature
			.MainThread
			.Testing
			.Runs
			.Update(RunIdentifier, |Entry| {
				if let Some(Object) = Entry.as_object_mut() {
					Object.insert(
						"status".to_string(),
						Value::String(StatusName.to_string()),
					);

					Object.insert(
						"finishedAt".to_string(),
						json!(NowMillis()),
					);
				}
			});

		let _ = self.ApplicationHandle.emit(
			SkyEvent::Enum::TestsRunEnded.AsStr(),
			json!({
				"controllerId": Controller,
				"results": Results,
				"runId": RunIdentifier,
				"status": StatusName,
			}),
		);

		// The run is terminal now; keep `ActiveRuns` limited to in-flight runs
		// and prune the oldest finished records in the shared run registry.
		self.ApplicationState
			.TestProviderState
			.write()
			.ActiveRuns
			.remove(RunIdentifier);

		let _ = self.PublishTestRunResults(RunIdentifier).await;

		self.RetainFinishedRunsAndDispose().await;

		dev_log!(
			"extensions",
			"[TestProvider] Test run '{}' completed with status {:?}",
			RunIdentifier,
			FinalStatus
		);

		if let Err(Error) = Response {
			return Err(Error_Common::Enum::IPCError { Description:Error });
		}

		Ok(())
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

#[cfg(test)]
mod Test {
	use super::*;

	/// Numeric-handle run keys and extHost state numbers keep their wire
	/// encoding.
	#[test]
	fn numeric_run_keys_and_state_numbers() {
		assert_eq!(TestRunKey(7), "test-run-7");

		assert_eq!(TestRunStatusNumber(&TestRunStatus::Enum::Queued), 1);

		assert_eq!(TestRunStatusNumber(&TestRunStatus::Enum::Running), 2);

		assert_eq!(TestRunStatusNumber(&TestRunStatus::Enum::Passed), 3);

		assert_eq!(TestRunStatusNumber(&TestRunStatus::Enum::Failed), 4);

		assert_eq!(TestRunStatusNumber(&TestRunStatus::Enum::Skipped), 5);

		assert_eq!(TestRunStatusNumber(&TestRunStatus::Enum::Errored), 6);

		assert_eq!(ResultStateName(6), "errored");

		assert_eq!(ResultStateName(99), "unset");
	}
}
