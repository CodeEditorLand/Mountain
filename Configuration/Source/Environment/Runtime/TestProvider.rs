//! # LibraryMountain::Environment::Runtime::TestProvider: `Testing::QualityTesting` controller registry and run routing
//!
//! ## Contract
//!
//! - Declares the DTO children `TestControllerState`, `TestResult`, `TestRun`
//!   and `TestRunStatus`, and implements `Testing::QualityTesting` for
//!   `MountainEnvironment`.
//! - `RegisterTestController(<ControllerID>, <Label>) -> Result<(),
//!   Error_Common::Enum>`: stores a controller with sidecar `cocoon-main`,
//!   `IsActive: true` and supported types `unit`/`integration`, mirrors it into
//!   `Feature.MainThread.Testing.Controllers`, then emits `TestRegistered` plus
//!   `TestsControllerCreated` (`sky://tests/controller-created`) so Sky
//!   registers the controller adapter.
//! - `RunTests(<ControllerID>, <Request>) -> Result<(), Error_Common::Enum>`:
//!   looks up the controller, mints a numeric `test-run-<N>` run id from
//!   `Feature.MainThread.Testing.NextRunID` (so `GetTestRuns`/`EndTestRun` can
//!   address it by numeric handle), records a `Queued` run, mirrors it into
//!   `Feature.MainThread.Testing.Runs` (shared with `MainThreadTesting`), emits
//!   `TestRunStarted` plus `TestsRunStarted` (`sky://tests/run-started`) with
//!   the run/profile/include/exclude shape, and either runs it through
//!   `RunProxiedTests` or marks it `Skipped` (and emits `TestsRunEnded`) when
//!   no sidecar is attached. A sidecar-less (native) controller is an explicit
//!   unsupported outcome: the run records `status: "skipped"`, `unsupported:
//!   true` and a `reason`, and `TestsRunEnded` carries the same
//!   `unsupported`/`reason` fields so Sky and diagnostics can tell "no runner"
//!   apart from a user-requested skip. The `ActiveRuns` entry is dropped once
//!   the run reaches a terminal status (proxy finish, skipped native run or
//!   `EndTestRun`).
//! - `RunProxiedTests`: marks the run `Running`, resolves the ext-host run
//!   profile (from `profileId` on the request or the first profile published
//!   for the controller in `ApplicationState.Feature.MainThread.Testing`),
//!   reverse-calls Cocoon `ExtHostTesting$runControllerTests` with `{
//!   ControllerIdentifier, ProfileIdentifier, RunIdentifier, TestRunRequest }`
//!   (normalized `include`/`exclude`) and a 300 s timeout, merges the returned
//!   error envelopes into the shared MainThread run, reads the real per-test
//!   outcomes that `MainThreadTesting.applyTestRunUpdates` stored there,
//!   computes the final status, stores it in both registries and emits
//!   `TestsRunEnded` (`sky://tests/run-ended`) plus `TestRunStatusChanged`.
//! - `CalculateRunStatus`: empty results -> `Passed`; any `Errored` ->
//!   `Errored`; else any `Failed` -> `Failed`; else `Passed`; unknown run ->
//!   `Errored`.
//! - `RegisterTestFollowupProvider(<ProviderHandle>, <SideCarIdentifier>) ->
//!   Result<(), Error_Common::Enum>`: stores `{ handle, sidecar }` in
//!   `Feature.MainThread.Services.TestFollowupProviders` and emits
//!   `TestPayload` (`sky://test/payload`).
//! - `CreateTestRun(<ControllerID>, <Request>) -> Result<u32,
//!   Error_Common::Enum>`: validates the controller in
//!   `TestProviderState.Controllers` or
//!   `Feature.MainThread.Testing.Controllers`, mints a numeric handle from
//!   `Feature.MainThread.Testing.NextRunID`, stores a queued run under
//!   `test-run-<N>` in `Feature.MainThread.Testing.Runs` (same shape as
//!   `MainThreadTesting`), emits `TestsRunStarted` (`sky://tests/run-started`)
//!   and returns the handle.
//! - `EndTestRun(<RunID>) -> Result<(), Error_Common::Enum>`: resolves
//!   `test-run-<RunID>` (or `TestRunNotFound`), derives the terminal status
//!   from the run's results map, stores `status`/`finishedAt` and emits
//!   `TestsRunEnded` (`sky://tests/run-ended`).
//! - `PublishTestResults(<RunID>, <Results>) -> Result<(),
//!   Error_Common::Enum>`: resolves the run (or `TestRunNotFound`), stores each
//!   result in the run's `results` map keyed by test id, emits one
//!   `TestsResult` (`sky://tests/result`) per result, and emits
//!   `TestsRunUpdated` (`sky://tests/run-updated`) with synthetic test items
//!   plus state updates so Sky can apply per-test states to numeric-handle
//!   runs.
//! - Extension-host testing callbacks (state machine `RunStarted` ->
//!   `ResultsPublished` -> `RunDisposed`/`Cancelled`): every run record starts
//!   with `phase: "RunStarted"`. When a run reaches a terminal state
//!   (`RunProxiedTests`, `EndTestRun`, the skipped native arm, and the
//!   `MainThreadTesting` `runTests`/`finishedExtensionTestRun` arms) Mountain
//!   builds the vanilla `ISerializedTestResults` shape from the real stored
//!   `results` map and `Items` registry (`SerializeTestRun`) and sends
//!   `ExtHostTesting$publishTestResults` to Cocoon (`PublishTestRunResults`),
//!   which fires the extension host's `onDidChangeTestResults`; the run then
//!   records `phase: "ResultsPublished"` and `resultsPublishedAt`. A publish is
//!   sent at most once per run and only for terminal runs with a `finishedAt`
//!   (or terminal `status`); no result item is invented. `SerializeTestRun`
//!   fills each serialized task state's `messages` from the run's stored
//!   `$appendTestMessagesInRun` entries keyed by `(taskId, testID)`, attaches
//!   each task's real output buffers from the stored `$appendOutputToRun`
//!   entries as `output`, and sets each task's `hasCoverage` from the stored
//!   `$appendCoverage` entries naming that task (per-task, not run-wide).
//! - `RetainFinishedRunsAndDispose` prunes finished runs and sends
//!   `ExtHostTesting$disposeRun` for every removed run id; `DisposeTestRun`
//!   sends the notification and marks a retained record `phase: "RunDisposed"`.
//!   `MainThreadTesting.unregisterTestController` disposes each removed run.
//! - `DefaultRunProfiles` builds `{ controllerID: [profileId, ...] }` from the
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
//! - `UpdateTestItems(<ControllerID>, <Items>) -> Result<(),
//!   Error_Common::Enum>`: validates the controller, stores each item in
//!   `Feature.MainThread.Testing.Items` keyed by test id with a `controllerID`
//!   field, and emits `TestPayload` with `{ kind: "testItemsUpdated", ... }`.
//! - `GetTestResults() -> Result<Value, Error_Common::Enum>`: returns `{ runs,
//!   results, providerRuns }` from `Feature.MainThread.Testing.Runs` plus the
//!   in-flight runs in `TestProviderState.ActiveRuns` (completed runs are
//!   removed from that registry).
//! - `GetTestItems(<ControllerID>) ->
//!   Result<Vec<Testing::DTO::Item::TestItem::ItemTestItem>, ...>`: maps the
//!   stored item JSON to `TestItem`; an unknown controller with no items
//!   returns `TestControllerNotFound`.
//! - `RefreshTestController(<ControllerID>) -> Result<(), Error_Common::Enum>`:
//!   validates the controller, reverse-calls Cocoon `test.refreshTests` with `{
//!   controllerID }` (30 s timeout; the existing Cocoon reverse route maps it
//!   to `ExtHostTesting.$refreshTests`) for a sidecar-backed controller,
//!   records the reverse state (`refreshStatus` `refreshing -> completed |
//!   failed`, `refreshRequestedAt`, `lastRefreshedAt`, `refreshCount`,
//!   `lastRefreshError`) on the MainThread testing controller entry, and emits
//!   `TestPayload` with `{ kind: "refreshTestController", controllerID, status
//!   }`. A sidecar-less native controller has no runner to refresh: the
//!   controller entry is marked `refreshStatus: "unsupported"` and the payload
//!   carries `status: "unsupported"` plus a reason; a failed reverse call emits
//!   `status: "failed"` and returns `IPCError`.
//! - `GetTestRuns() ->
//!   Result<Vec<Testing::DTO::Run::TestRun::TestProviderTestRun>,
//!   Error_Common::Enum>`: maps the numeric `test-run-<N>` runs from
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
//! - `ActiveRuns` holds only in-flight provider runs: a run is removed when it
//!   reaches a terminal status (proxy finish, skipped native run or
//!   `EndTestRun`) or when its controller is unregistered through the
//!   `MainThreadTesting` path. Completed runs remain in the shared
//!   `Feature.MainThread.Testing.Runs` registry and are pruned there to the
//!   most recent `MaxFinishedRuns` entries.
//! - `RegisterTestController` (and the `MainThreadTesting` mirror) still
//!   assigns `cocoon-main` as the sidecar because the `Testing::QualityTesting`
//!   registration carries no sidecar argument; a controller registered for a
//!   different sidecar is not expressible through this trait. `RunTests` routes
//!   `$runControllerTests` and `SendTestingNotification` routes the run
//!   callbacks to the sidecar stored on the controller/run, falling back to
//!   `cocoon-main`.
//! - Result-parse failures and status-update failures inside `RunProxiedTests`
//!   are logged and swallowed; only the proxy failure returns `Err`.
//! - The ext host's `$runControllerTests` returns only per-request error
//!   envelopes; detailed per-test outcomes stream through `MainThreadTesting`
//!   (`applyTestRunUpdates`) into
//!   `Feature.MainThread.Testing.Runs[RunIdentifier].results` and are read back
//!   here after the proxy returns. `TestProviderState.ActiveRuns` mirrors only
//!   the parsed error envelopes and the final status.
//! - `GetTestRuns` exposes the numeric-handle runs from
//!   `Feature.MainThread.Testing.Runs` (both `CreateTestRun` and `RunTests` now
//!   key runs as `test-run-<N>`); `TestProviderState.ActiveRuns` is keyed by
//!   the same run id and appears in `GetTestResults().providerRuns` while the
//!   run is in flight.
//! - Result state numbers follow the extHost `TestResultState` encoding
//!   (`1`=Queued through `6`=Errored) used by `MainThreadTesting`;
//!   `GetTestItems` reads stored item JSON and synthesizes missing `label` /
//!   `children` defaults.
//! - `RefreshTestController` awaits the Cocoon `test.refreshTests` request and
//!   fails with `IPCError` when that request fails; it does not itself wait for
//!   the provider's re-published items (the ext host reports those later
//!   through `updateTestItems`). A sidecar-less native controller only records
//!   and emits the explicit `unsupported` state (no runner exists to refresh).
//! - Emit failures in the newer methods return `IPCError` even though the state
//!   mutation may already have happened.
//! - `PublishTestResults` emits one `sky://tests/result` per result and leaves
//!   the run status to `EndTestRun`.
//! - The `OnDid*` overrides record listener handles in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only and delivers
//!   nothing; test events fan out out-of-band through `sky://tests/*` channels
//!   and Cocoon testing notifications.
//! - `PublishTestRunResults` sends only a notification; it cannot confirm that
//!   the extension host handled `$publishTestResults` (Vine accepts the frame),
//!   so `ResultsPublished` means "handed to Cocoon", not "event observed". A
//!   run that is cancelled after `ResultsPublished` is not re-published. The
//!   workbench cancel path now goes through Mountain's standalone
//!   `cancelExtensionTestRun` Track effect (`MainThreadTesting`), which sends
//!   `$cancelExtensionTestRun` and finalizes the matching Mountain run record
//!   as `cancelled`; a cancel arriving only through Cocoon is reflected in
//!   Mountain once the ext host reports `$finishedExtensionTestRun`.
//! - `SerializeTestRun` flattens the run's stored per-test results into the
//!   vanilla `items` array (one entry per test id) and aligns each item's
//!   `tasks` array with the run's `tasks` registry (synthesizing the `run` task
//!   when no task record exists). Each task state's `messages` carries the
//!   stored serialized `ITestMessage` entries for that `(taskId, testID)` and
//!   each serialized task carries an `output` array of its stored output
//!   buffers (`{ location, output, testID }`); the vanilla ext host
//!   `TestResults.to` converter only reads error-type messages, so `output` and
//!   output-type messages are a Land extension for other consumers.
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

pub mod Contract;

pub mod Helpers;

pub mod Methods;

#[cfg(test)]
mod Test;
