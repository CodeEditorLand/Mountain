//! # CreateEffectForRequest::MainThread::Families::MainThreadTesting::CreateEffect: testing family effect constructor
//!
//! ## Contract
//!
//! - `Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   builds the effect for each claimed method, or returns `None` when the
//!   method is not in the set.
//! - The claimed method set is `Matches::Fn` in the sibling `Matches` leaf.
//! - `MUST` keep real state in `ApplicationState.Feature.MainThread.Testing`:
//!   controllers, test items, runs (results/tasks/status), profiles, run
//!   configurations, output, coverage, messages, diffs and retirement marks.
//! - `registerTestController` / `unregisterTestController` mirror the
//!   controller into `ApplicationState.TestProviderState.Controllers` (and drop
//!   its active runs on unregister) so `Testing::Trait::RunTests` can resolve
//!   controllers created through the ext-host path.
//! - `addTestsToRun` / `applyTestRunUpdates` accept `id` / `extID` / `testID`
//!   item keys and stamp `controllerID` from the run when the item does not
//!   carry one.
//! - `MUST` fan the lifecycle out to Sky: `registerTestController` emits
//!   `sky://tests/controller-created`; `runTests`/`startedExtensionTestRun`
//!   emit `sky://tests/run-started`; `startedTestRunTask`/`finishedTestRunTask`
//!   emit `sky://tests/task-started`/`sky://tests/task-finished`;
//!   `applyTestRunUpdates` (and the direct `appendOutputToRun`/
//!   `appendTestMessagesInRun`/`updateTestStateInRun` arms) emit
//!   `sky://tests/run-updated` with the ordered ext-host updates;
//!   `finishedExtensionTestRun` and the completed `runTests` proxy emit
//!   `sky://tests/run-ended`; `publishTestRunProfile`, `updateTestRunConfig`
//!   and `removeTestProfile` emit `sky://tests/profile`,
//!   `sky://tests/profile-updated` and `sky://tests/profile-removed`;
//!   `publishDiff` emits `sky://tests/diff`; result state updates still emit
//!   `sky://tests/result` for DOM mirrors. Every emit failure is logged and
//!   swallowed.
//! - `runTests` drives the real ext-host run: it records a `test-run-<N>` run
//!   in `Feature.MainThread.Testing.Runs`, calls Cocoon
//!   `ExtHostTesting$runControllerTests` with that run id, merges the returned
//!   error envelopes (emitting synthetic test/state updates for them),
//!   finalizes the status from the stored per-test results and emits
//!   `sky://tests/run-ended`.
//! - `MUST` answer awaited calls with typed values: `runTests` returns the
//!   minted run id (or `null` when the request has no targets) and every
//!   notification returns `null`.
//! - `getCoverageDetails` implements the vanilla `(resultId, taskIndex, uri,
//!   token)` contract: it resolves the stored `$appendCoverage` entry for the
//!   run (by task index, or a task id string for legacy senders) and URI, then
//!   reverse-calls Cocoon `ExtHostTesting$getCoverageDetails(coverageID,
//!   undefined, token)` so the real per-line details come from the ext host's
//!   coverage tracker. When the entry carries no coverage id, or the reverse
//!   call fails, it falls back to any stored `detailedCoverage` array and
//!   answers `[]` otherwise.
//! - Refuses an unknown run/controller silently: updates are dropped, removals
//!   are no-ops (mechanism: `Registry` `Option`/`bool` returns).
//! - Extension-host callback state machine: every run record starts with
//!   `phase: "RunStarted"`. When `runTests` or `finishedExtensionTestRun`
//!   finalizes a run, the real stored results are published to Cocoon through
//!   `ExtHostTesting$publishTestResults` (`PublishTestRunResults`), which fires
//!   the extension host's `onDidChangeTestResults`, and the run moves to
//!   `phase: "ResultsPublished"`. Pruned runs are sent
//!   `ExtHostTesting$disposeRun` (`RetainFinishedRunsAndDispose`), and
//!   `unregisterTestController` disposes every removed run (`phase:
//!   "RunDisposed"` when the record survives) after sending
//!   `ExtHostTesting$cancelExtensionTestRun(runId, undefined)` for each
//!   non-terminal run.
//! - `publishTestRunProfile`, `updateTestRunConfig`, `removeTestProfile` and
//!   `unregisterTestController` refresh the extension host's default-profile
//!   view by sending `ExtHostTesting$setDefaultRunProfiles` with the
//!   `isDefault` profiles from `Feature.MainThread.Testing.Profiles`;
//!   `updateTestRunConfig` also merges its patch into the stored profile so
//!   `isDefault`/`label`/`tag` changes are visible there.
//! - `publishDiff` accumulates every batch per controller in
//!   `Feature.MainThread.Testing.Diffs`. `subscribeToDiffs` builds a full
//!   reviver batch (mirroring the workbench `getReviverDiff()`): an
//!   `IncrementPendingExtHosts` op, Add ops for every test item in
//!   `Feature.MainThread.Testing.Items`, then every accumulated `publishDiff`
//!   batch in publish order, and sends it as `ExtHostTesting$acceptDiff` so the
//!   ext host's mirrored test collection receives the same diff state Mountain
//!   holds.
//! - `cancelExtensionTestRun` is the standalone Mountain cancel command:
//!   accepts `{ runId, taskId }` or positional `(runId, taskId)` (`null`/empty
//!   ids cancel every run / every task), sends
//!   `ExtHostTesting$cancelExtensionTestRun(runId, taskId)`, and finalizes the
//!   matching in-flight Mountain run records as `cancelled` (or every
//!   non-terminal run when no run id is given): `status: "cancelled"`,
//!   `finishedAt`, `cancelledAt`, `phase: "Cancelled"`, emits
//!   `sky://tests/run-ended`, drops the `ActiveRuns` entry and publishes the
//!   stored results once (`PublishTestRunResults`, phase `ResultsPublished`).
//!   State machine: `RunStarted -> Cancelled -> ResultsPublished`. An unknown
//!   run id is still forwarded to the ext host so it can cancel its tracker.
//!
//! ## Limits
//!
//! - Does not execute tests itself: the extension host remains the test runner
//!   and reports results through `applyTestRunUpdates`/`finished*`.
//! - `runTests` awaits the Cocoon run RPC (300 s timeout); a proxy failure
//!   finalizes the run as `errored`; multiple targets run sequentially because
//!   each proxy call is awaited for its final status.
//! - Coverage is stored in `Feature.MainThread.Testing.Coverage` and emitted as
//!   `sky://tests/coverage`; applying coverage to the workbench and pulling
//!   detailed per-line coverage for the workbench `TestCoverage` object is
//!   owned by Rest's `ApplyTestCoverage`/`__CEL_SERVICES__` relay (the
//!   `test.getCoverageDetails` Cocoon reverse route). Mountain's own
//!   `getCoverageDetails` only serves the ext-host/extension
//!   `getDetailedCoverage` path. Its numeric `taskIndex` addresses the stored
//!   coverage entries (one per `$appendCoverage` call) rather than the run's
//!   full task list, so a multi-task run with only some tasks covered can shift
//!   the index; a task id string still matches `taskId` exactly.
//! - Finished runs are pruned to the most recent `MaxFinishedRuns` entries by
//!   `TestingState::RetainFinishedRuns` after `runTests` completes and on
//!   `finishedExtensionTestRun` (their outputs, coverage and messages are
//!   dropped with them); retired items and diffs are retained in memory and
//!   nothing is persisted.
//! - Emit failures never fail the effect; they are logged at warn level.
//! - The ext-host callbacks are fire-and-forget notifications; a failed send is
//!   logged and the run stays publishable until a later attempt succeeds.
//! - `finishedExtensionTestRun` publishes the result before pruning; a run that
//!   never receives a terminal status is never published.
//! - `subscribeToDiffs` builds the reviver Add ops from Mountain's
//!   `Feature.MainThread.Testing.Items` registry (items reported through
//!   `UpdateTestItems`/`addTestsToRun`/`applyTestRunUpdates`) plus the
//!   accumulated `publishDiff` ops; it is not the workbench's own live
//!   collection diff. The accumulated per-controller diff history is retained
//!   until `unregisterTestController` clears it.

/// Builds the testing effect for `MethodName`, or `None` when not matched.
pub fn Fn<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"registerTestController" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Testing;

				let ControllerID = KeyAt(&Parameters, 0);

				if ControllerID.is_empty() {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::Struct::New(
							"Effect:MainThreadTesting",
						),
					);
				}

				let Label = KeyAt(&Parameters, 1);

				let Capabilities = ValueAt(&Parameters, 2);

				crate::MainThreadWrite!(
					State.Controllers,
					Insert(
						ControllerID.clone(),
						json!({
							"capabilities": Capabilities,
							"controllerID": ControllerID,
							"label": Label,
						}),
					)
				);

				// Keep the Testing trait registry in sync so a
				// provider-initiated `Testing::Trait::RunTests` can find a
				// controller created through the ext-host `MainThreadTesting`
				// path.
				#[cfg(not(feature = "ReactorTestProvider"))]
				let _ = {
					let mut ProviderState = run_time
						.Environment
						.ApplicationState
						.TestProviderState
						.write();

					ProviderState.Controllers.insert(
						ControllerID.clone(),
						TestControllerState::Struct {
							ControllerIdentifier:ControllerID.clone(),

							IsActive:true,

							Label:Label.clone(),

							SideCarIdentifier:Some("cocoon-main".to_string()),

							SupportedTestTypes:vec![
								"unit".to_string(),
								"integration".to_string(),
							],
						},
					);
				};

				#[cfg(feature = "ReactorTestProvider")]
				let _ = {
					let ProviderState = run_time
						.Environment
						.ApplicationState
						.TestProviderState
						.read()
						.Handle
						.clone();

					ProviderState
						.InsertController(
							ControllerID.clone(),
							TestControllerState::Struct {
								ControllerIdentifier:ControllerID.clone(),

								IsActive:true,

								Label:Label.clone(),

								SideCarIdentifier:Some(
									"cocoon-main".to_string(),
								),

								SupportedTestTypes:vec![
									"unit".to_string(),
									"integration".to_string(),
								],
							},
						)
						.await;
				};

				let _ = crate::IPC::SkyEmit::LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					"sky://tests/controller-created",
					json!({
						"capabilities": Capabilities,
						"controllerID": ControllerID,
						"label": Label,
					}),
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadTesting",
					),
				)
			})
		},

		"unregisterTestController" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Testing;

				let ControllerID = KeyAt(&Parameters, 0);

				if ControllerID.is_empty() {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::Struct::New(
							"Effect:MainThreadTesting",
						),
					);
				}

				crate::MainThreadWrite!(
					State.Controllers,
					Remove(&ControllerID)
				);

				#[cfg(not(feature = "ReactorTestProvider"))]
				let _ = {
					let mut ProviderState = run_time
						.Environment
						.ApplicationState
						.TestProviderState
						.write();

					ProviderState.Controllers.remove(&ControllerID);

					ProviderState.ActiveRuns =
						std::mem::take(&mut ProviderState.ActiveRuns)
							.into_iter()
							.filter(|(_, Run)| {
								Run.ControllerIdentifier != ControllerID
							})
							.collect();
				};

				#[cfg(feature = "ReactorTestProvider")]
				let _ = {
					let ProviderState = run_time
						.Environment
						.ApplicationState
						.TestProviderState
						.read()
						.Handle
						.clone();

					ProviderState.UnregisterController(&ControllerID).await;
				};

				let ProfilePrefix = format!("{}/", ControllerID);

				for Key in State.Profiles.Keys() {
					if Key.starts_with(&ProfilePrefix) {
						crate::MainThreadWrite!(State.Profiles, Remove(&Key));

						if let Some(ProfileID) =
							Key.strip_prefix(&ProfilePrefix)
						{
							let _ = crate::IPC::SkyEmit::LogSkyEmit(
								&run_time.Environment.ApplicationHandle,
								"sky://tests/profile-removed",
								json!({
									"controllerID": ControllerID,
									"profileId": ProfileID,
								}),
							);
						}
					}
				}

				for Key in State.RunConfigs.Keys() {
					if Key.starts_with(&ProfilePrefix) {
						crate::MainThreadWrite!(State.RunConfigs, Remove(&Key));
					}
				}

				for Key in State.Items.Keys() {
					let Belongs = State
						.Items
						.Get(&Key)
						.and_then(|Item| {
							Item.get("controllerID")
								.and_then(Value::as_str)
								.map(|Text| Text == ControllerID.as_str())
						})
						.unwrap_or(false);

					if Belongs {
						crate::MainThreadWrite!(State.Items, Remove(&Key));
					}
				}

				let mut RunIDs = Vec::new();

				for Key in State.Runs.Keys() {
					let Belongs = State
						.Runs
						.Get(&Key)
						.and_then(|Run| {
							Run.get("controllerID")
								.and_then(Value::as_str)
								.map(|Text| Text == ControllerID.as_str())
						})
						.unwrap_or(false);

					if Belongs {
						RunIDs.push(Key);
					}
				}

				for RunID in RunIDs {
					let Active = State
						.Runs
						.Get(&RunID)
						.map(|Run| {
							let Status = Run
								.get("status")
								.and_then(Value::as_str)
								.unwrap_or("");

							!matches!(
								Status,
								"passed"
									| "failed"
									| "skipped"
									| "errored"
									| "cancelled"
							)
						})
						.unwrap_or(false);

					if Active {
						let _ = run_time
							.Environment
							.SendTestingNotification(
								"cancelExtensionTestRun",
								json!([RunID.clone(), Value::Null]),
							)
							.await;
					}

					crate::MainThreadWrite!(State.Runs, Remove(&RunID));

					crate::MainThreadWrite!(State.Outputs, Remove(&RunID));

					crate::MainThreadWrite!(State.Coverage, Remove(&RunID));

					crate::MainThreadWrite!(State.Messages, Remove(&RunID));

					run_time.Environment.DisposeTestRun(&RunID).await;
				}

				crate::MainThreadWrite!(State.Diffs, Remove(&ControllerID));

				run_time.Environment.PublishDefaultRunProfiles().await;

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadTesting",
					),
				)
			})
		},

		"updateController" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Testing;

				let ControllerID = KeyAt(&Parameters, 0);

				let Update = ValueAt(&Parameters, 1);

				if ControllerID.is_empty() {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::Struct::New(
							"Effect:MainThreadTesting",
						),
					);
				}

				if !State.Controllers.Contains(&ControllerID) {
					crate::MainThreadWrite!(
						State.Controllers,
						Insert(
							ControllerID.clone(),
							json!({ "controllerID": ControllerID }),
						)
					);
				}

				crate::MainThreadWrite!(
					State.Controllers,
					Merge(ControllerID, Update)
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadTesting",
					),
				)
			})
		},

		"publishTestRunProfile" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Testing;

				let Profile = ValueAt(&Parameters, 0);

				let ControllerID =
					ReadTextField(&Profile, &["controllerId", "controllerID"]);

				let ProfileIDValue = Profile
					.get("profileId")
					.or_else(|| Profile.get("profileID"))
					.cloned()
					.unwrap_or(Value::Null);

				let ProfileID = KeyText(&ProfileIDValue);

				if !ControllerID.is_empty() && !ProfileID.is_empty() {
					// Upstream `ITestRunProfile` uses
					// `controllerId`/`profileId` (numeric). Keep both spellings
					// in the stored record so the workbench, ext host and
					// legacy provider consumers resolve the same profile.
					let mut StoredProfile = Profile.clone();

					if let Some(Object) = StoredProfile.as_object_mut() {
						Object.insert(
							"controllerId".to_string(),
							json!(ControllerID.clone()),
						);

						Object.insert(
							"controllerID".to_string(),
							json!(ControllerID.clone()),
						);

						Object.insert(
							"profileId".to_string(),
							ProfileIDValue.clone(),
						);

						Object.insert(
							"profileID".to_string(),
							ProfileIDValue.clone(),
						);
					}

					crate::MainThreadWrite!(
						State.Profiles,
						Insert(
							format!("{}/{}", ControllerID, ProfileID),
							StoredProfile.clone(),
						)
					);

					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,
						"sky://tests/profile",
						json!({ "profile": StoredProfile }),
					);

					run_time.Environment.PublishDefaultRunProfiles().await;
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadTesting",
					),
				)
			})
		},

		"removeTestProfile" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Testing;

				let ControllerID = KeyAt(&Parameters, 0);

				let ProfileIDValue = ValueAt(&Parameters, 1);

				let ProfileID = KeyText(&ProfileIDValue);

				let Key = format!("{}/{}", ControllerID, ProfileID);

				crate::MainThreadWrite!(State.Profiles, Remove(&Key));

				crate::MainThreadWrite!(State.RunConfigs, Remove(&Key));

				if !ControllerID.is_empty() {
					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,
						"sky://tests/profile-removed",
						json!({
							"controllerId": ControllerID,
							"controllerID": ControllerID,
							"profileID": ProfileIDValue,
							"profileId": ProfileIDValue,
						}),
					);

					run_time.Environment.PublishDefaultRunProfiles().await;
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadTesting",
					),
				)
			})
		},

		"updateTestRunConfig" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Testing;

				let ControllerID = KeyAt(&Parameters, 0);

				let ProfileIDValue = ValueAt(&Parameters, 1);

				let ProfileID = KeyText(&ProfileIDValue);

				let Update = ValueAt(&Parameters, 2);

				let Key = format!("{}/{}", ControllerID, ProfileID);

				if State.Profiles.Contains(&Key) {
					crate::MainThreadWrite!(
						State.Profiles,
						Merge(Key.clone(), Update.clone())
					);
				}

				if State.RunConfigs.Contains(&Key) {
					crate::MainThreadWrite!(
						State.RunConfigs,
						Merge(Key, Update.clone())
					);
				} else {
					crate::MainThreadWrite!(
						State.RunConfigs,
						Insert(Key, Update.clone())
					);
				}

				if !ControllerID.is_empty() {
					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,
						"sky://tests/profile-updated",
						json!({
							"controllerId": ControllerID,
							"controllerID": ControllerID,
							"profileID": ProfileIDValue,
							"profileId": ProfileIDValue,
							"update": Update,
						}),
					);

					run_time.Environment.PublishDefaultRunProfiles().await;
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadTesting",
					),
				)
			})
		},

		"runTests" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Testing;

				let Request = ValueAt(&Parameters, 0);

				let Group =
					Request.get("group").cloned().unwrap_or(Value::Null);

				let Exclude = Request
					.get("exclude")
					.cloned()
					.unwrap_or_else(|| json!([]));

				let PreserveFocus = Request
					.get("preserveFocus")
					.cloned()
					.unwrap_or_else(|| json!(true));

				let Targets = Request
					.get("targets")
					.and_then(Value::as_array)
					.cloned()
					.unwrap_or_default();

				let mut FirstRunID = Value::Null;

				for TargetRequest in Targets {
					let ControllerID = ReadTextField(
						&TargetRequest,
						&["controllerId", "controllerID"],
					);

					let mut ProfileID = ReadTextField(
						&TargetRequest,
						&["profileId", "profileID"],
					);

					if ProfileID.is_empty() {
						let Prefix = format!("{}/", ControllerID);

						ProfileID = State
							.Profiles
							.Keys()
							.into_iter()
							.find_map(|Key| {
								Key.strip_prefix(&Prefix).map(str::to_string)
							})
							.unwrap_or_default();
					}

					let TestIDs = TargetRequest
						.get("testIds")
						.or_else(|| TargetRequest.get("testIDs"))
						.or_else(|| TargetRequest.get("include"))
						.cloned()
						.unwrap_or_else(|| json!([]));

					let RunID = format!(
						"test-run-{}",
						crate::MainThreadNext!(State.NextRunID)
					);

					crate::MainThreadWrite!(
						State.Runs,
						Insert(
							RunID.clone(),
							json!({
								"controllerID": ControllerID,
								"exclude": Exclude,
								"group": Group,
								"include": TestIDs,
								"phase": "RunStarted",
								"preserveFocus": PreserveFocus,
								"profileId": ProfileID,
								"results": {},
								"runId": RunID,
								"startedAt": NowMillis(),
								"status": "running",
								"tasks": {},
							}),
						)
					);

					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,
						"sky://tests/run-started",
						json!({
							"continuous": false,
							"controllerID": ControllerID,
							"exclude": Exclude,
							"group": Group,
							"id": RunID,
							"include": TestIDs,
							"preserveFocus": PreserveFocus,
							"profileId": ProfileID,
							"runId": RunID,
							"source": "runTests",
							"target": TargetRequest,
						}),
					);

					if FirstRunID.is_null() {
						FirstRunID = json!(RunID);
					}

					// Drive the ext-host run with the minted run id so its
					// `$applyTestRunUpdates` notifications land on the same
					// `Feature.MainThread.Testing.Runs` record and flow back to
					// Sky through `sky://tests/run-updated`.
					let HostRequest = json!({
						"controllerID": ControllerID,
						"exclude": Exclude,
						"include": TestIDs,
						"profileId": ProfileID,
					});

					let RPCParams = json!({
						"ControllerIdentifier": ControllerID,
						"ProfileIdentifier": ProfileID,
						"RunIdentifier": RunID,
						"TestRunRequest": HostRequest,
					});

					let Response = ProxyCocoon(
						&run_time,
						IPCTarget::Enum::ExtHostTesting,
						"runControllerTests",
						RPCParams,
						300000,
					)
					.await;

					// `$applyTestRunUpdates` is a fire-and-forget notification
					// from the ext host; give it a short window to land before
					// deriving the run status. Runs with no per-test states
					// settle after the bounded wait.
					for _ in 0..10 {
						let HasResults = State
							.Runs
							.Get(&RunID)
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

						tokio::time::sleep(std::time::Duration::from_millis(
							25,
						))
						.await;
					}

					let mut ErrorUpdates:Vec<Value> = Vec::new();

					if let Ok(Value::Array(Envelopes)) = &Response {
						for Envelope in Envelopes {
							let TestID = Envelope
								.get("TestIdentifier")
								.and_then(Value::as_str)
								.unwrap_or("")
								.to_string();

							if TestID.is_empty() {
								continue;
							}

							let StatusName = Envelope
								.get("Status")
								.and_then(Value::as_str)
								.unwrap_or("Errored");

							let TestState = match StatusName {
								"Passed" => 3u64,
								"Failed" => 4,
								"Skipped" => 5,
								_ => 6,
							};

							let Record = json!({
								"duration": Envelope.get("DurationMs").cloned().unwrap_or(Value::Null),
								"message": Envelope.get("ErrorMessage").cloned().unwrap_or(Value::Null),
								"state": TestState,
								"taskId": "run",
								"testID": TestID,
							});

							let TestIDForUpdate = TestID.clone();

							let RecordForUpdate = Record.clone();

							crate::MainThreadWrite!(
								State.Runs,
								UpdateEntry(&RunID, move |Run| {
									let Results = Run
										.entry("results".to_string())
										.or_insert_with(|| json!({}));

									if let Some(Object) =
										Results.as_object_mut()
									{
										Object.insert(
											TestIDForUpdate.clone(),
											RecordForUpdate.clone(),
										);
									}
								})
							);

							let Label = Envelope
								.get("FullName")
								.and_then(Value::as_str)
								.filter(|Text| !Text.is_empty())
								.unwrap_or(TestID.as_str())
								.to_string();

							ErrorUpdates.push(json!({
								"tests": [{
									"extID": TestID,
									"label": Label,
									"range": null,
									"tags": [],
								}],
								"type": "tests",
							}));

							ErrorUpdates.push(json!({
								"duration": Envelope.get("DurationMs").cloned().unwrap_or(Value::Null),
								"state": TestState,
								"taskId": "run",
								"testID": TestID,
								"type": "state",
							}));
						}
					}

					if !ErrorUpdates.is_empty() {
						let _ = crate::IPC::SkyEmit::LogSkyEmit(
							&run_time.Environment.ApplicationHandle,
							"sky://tests/run-updated",
							json!({
								"controllerID": ControllerID,
								"runId": RunID,
								"updates": ErrorUpdates,
							}),
						);
					}

					let Results = State
						.Runs
						.Get(&RunID)
						.and_then(|Run| Run.get("results").cloned())
						.unwrap_or_else(|| json!({}));

					let Status = if Response.is_err() {
						"errored"
					} else {
						RunStatusFromResults(&Results)
					};

					crate::MainThreadWrite!(
						State.Runs,
						Update(&RunID, move |Entry| {
							if let Some(Object) = Entry.as_object_mut() {
								Object.insert(
									"status".to_string(),
									Value::String(Status.to_string()),
								);

								Object.insert(
									"finishedAt".to_string(),
									json!(NowMillis()),
								);
							}
						})
					);

					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,
						"sky://tests/run-ended",
						json!({
							"controllerID": ControllerID,
							"results": Results,
							"runId": RunID,
							"status": Status,
						}),
					);

					let _ = run_time
						.Environment
						.PublishTestRunResults(&RunID)
						.await;

					run_time.Environment.RetainFinishedRunsAndDispose().await;
				}

				Ok(FirstRunID)
			})
		},

		"startedExtensionTestRun" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Testing;

				let DTO = ValueAt(&Parameters, 0);

				let ControllerID =
					ReadTextField(&DTO, &["controllerId", "controllerID"]);

				#[cfg(not(feature = "ReactorMainThread"))]
				let RunID = DTO
					.get("id")
					.and_then(Value::as_str)
					.map(str::to_string)
					.unwrap_or_else(|| {
						format!("test-run-{}", State.NextRunID.Next())
					});

				#[cfg(feature = "ReactorMainThread")]
				let RunID = match DTO.get("id").and_then(Value::as_str) {
					Some(ID) => ID.to_string(),

					None => {
						format!("test-run-{}", State.NextRunID.Next().await)
					},
				};

				let ProfileID = DTO
					.pointer("/profile/id")
					.map(KeyText)
					.or_else(|| {
						DTO.get("profileId")
							.or_else(|| DTO.get("profileID"))
							.map(KeyText)
					})
					.unwrap_or_default();

				let Continuous = DTO
					.get("continuous")
					.and_then(Value::as_bool)
					.unwrap_or(false);

				let Exclude =
					DTO.get("exclude").cloned().unwrap_or_else(|| json!([]));

				let Include =
					DTO.get("include").cloned().unwrap_or_else(|| json!([]));

				let PreserveFocus = DTO
					.get("preserveFocus")
					.cloned()
					.unwrap_or_else(|| json!(true));

				let Persist =
					DTO.get("persist").cloned().unwrap_or_else(|| json!(true));

				crate::MainThreadWrite!(
					State.Runs,
					Insert(
						RunID.clone(),
						json!({
							"continuous": Continuous,
							"controllerID": ControllerID,
							"exclude": Exclude,
							"include": Include,
							"phase": "RunStarted",
							"persist": Persist,
							"preserveFocus": PreserveFocus,
							"profileId": ProfileID,
							"results": {},
							"runId": RunID,
							"startedAt": NowMillis(),
							"status": "running",
							"tasks": {},
						}),
					)
				);

				let _ = crate::IPC::SkyEmit::LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					"sky://tests/run-started",
					json!({
						"continuous": Continuous,
						"controllerID": ControllerID,
						"exclude": Exclude,
						"id": RunID,
						"include": Include,
						"persist": Persist,
						"preserveFocus": PreserveFocus,
						"profile": DTO.get("profile").cloned().unwrap_or(Value::Null),
						"profileId": ProfileID,
						"runId": RunID,
						"source": "startedExtensionTestRun",
					}),
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadTesting",
					),
				)
			})
		},

		"finishedExtensionTestRun" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Testing;

				let RunID = KeyAt(&Parameters, 0);

				let Some(Run) = State.Runs.Get(&RunID) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::Struct::New(
							"Effect:MainThreadTesting",
						),
					);
				};

				let ControllerID = Run
					.get("controllerID")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let Results =
					Run.get("results").cloned().unwrap_or_else(|| json!({}));

				let Status = RunStatusFromResults(&Results);

				crate::MainThreadWrite!(
					State.Runs,
					Update(&RunID, move |Entry| {
						if let Some(Object) = Entry.as_object_mut() {
							Object.insert(
								"status".to_string(),
								Value::String(Status.to_string()),
							);

							Object.insert(
								"finishedAt".to_string(),
								json!(NowMillis()),
							);
						}
					})
				);

				let _ = crate::IPC::SkyEmit::LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					"sky://tests/run-ended",
					json!({
						"controllerID": ControllerID,
						"results": Results,
						"runId": RunID,
						"status": Status,
					}),
				);

				let _ =
					run_time.Environment.PublishTestRunResults(&RunID).await;

				run_time.Environment.RetainFinishedRunsAndDispose().await;

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadTesting",
					),
				)
			})
		},

		"startedTestRunTask" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Testing;

				let RunID = KeyAt(&Parameters, 0);

				let Task = ValueAt(&Parameters, 1);

				let TaskID = Task
					.get("id")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				if !TaskID.is_empty() {
					let TaskIDForUpdate = TaskID.clone();

					let TaskForUpdate = Task.clone();

					crate::MainThreadWrite!(
						State.Runs,
						UpdateEntry(&RunID, move |Run| {
							let Tasks = Run
								.entry("tasks".to_string())
								.or_insert_with(|| json!({}));

							if let Some(Object) = Tasks.as_object_mut() {
								Object.insert(
									TaskIDForUpdate.clone(),
									TaskForUpdate.clone(),
								);
							}
						})
					);

					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,
						"sky://tests/task-started",
						json!({
							"runId": RunID,
							"task": Task,
						}),
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadTesting",
					),
				)
			})
		},

		"finishedTestRunTask" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Testing;

				let RunID = KeyAt(&Parameters, 0);

				let TaskID = KeyAt(&Parameters, 1);

				if !TaskID.is_empty() {
					let TaskIDForUpdate = TaskID.clone();

					crate::MainThreadWrite!(
						State.Runs,
						UpdateEntry(&RunID, move |Run| {
							if let Some(Tasks) = Run
								.get_mut("tasks")
								.and_then(Value::as_object_mut)
							{
								Tasks.remove(&TaskIDForUpdate);
							}
						})
					);

					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,
						"sky://tests/task-finished",
						json!({
							"runId": RunID,
							"taskId": TaskID,
						}),
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadTesting",
					),
				)
			})
		},

		"applyTestRunUpdates" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Testing;

				let ControllerID = KeyAt(&Parameters, 0);

				let RunID = KeyAt(&Parameters, 1);

				let Raw = ValueAt(&Parameters, 2);

				let Updates = Raw
					.get("value")
					.and_then(Value::as_array)
					.cloned()
					.or_else(|| Raw.as_array().cloned())
					.unwrap_or_default();

				let mut NormalizedUpdates:Vec<Value> =
					Vec::with_capacity(Updates.len());

				for Update in &Updates {
					let UpdateType = Update
						.get("type")
						.and_then(Value::as_str)
						.unwrap_or("");

					let mut Normalized = Update.clone();

					match UpdateType {
						"state" => {
							// Upstream `TestRunUpdate` spells this `testId`;
							// legacy Mountain producers used `testID`. Accept
							// both and emit the normalized record.
							let TestID = ReadTextField(
								Update,
								&["testId", "testID", "id"],
							);

							let TaskID =
								ReadTextField(Update, &["taskId", "taskID"]);

							let TestState = Update
								.get("state")
								.and_then(Value::as_u64)
								.unwrap_or(0);

							if !TestID.is_empty() {
								let Record = json!({
									"duration": Update.get("duration").cloned().unwrap_or(Value::Null),
									"message": Update.get("message").cloned().unwrap_or(Value::Null),
									"state": TestState,
									"taskId": TaskID,
									"testID": TestID,
								});

								let TestIDForUpdate = TestID.clone();

								let RecordForUpdate = Record.clone();

								crate::MainThreadWrite!(
									State.Runs,
									UpdateEntry(&RunID, move |Run| {
										let Results = Run
											.entry("results".to_string())
											.or_insert_with(|| json!({}));

										if let Some(Object) =
											Results.as_object_mut()
										{
											Object.insert(
												TestIDForUpdate.clone(),
												RecordForUpdate.clone(),
											);
										}
									},)
								);

								if let Some(Object) = Normalized.as_object_mut()
								{
									Object.insert(
										"taskId".to_string(),
										json!(TaskID.clone()),
									);

									Object.insert(
										"testID".to_string(),
										json!(TestID.clone()),
									);
								}

								let _ = crate::IPC::SkyEmit::LogSkyEmit(
									&run_time.Environment.ApplicationHandle,
									"sky://tests/result",
									json!({
										"controllerID": ControllerID,
										"duration": Update.get("duration").cloned().unwrap_or(Value::Null),
										"message": Update.get("message").cloned().unwrap_or(Value::Null),
										"runId": RunID,
										"state": TestState,
										"stateName": StateName(TestState),
										"taskId": TaskID,
										"testID": TestID,
									}),
								);
							}
						},

						"output" => {
							NormalizeTestUpdate(&mut Normalized, Update);

							crate::MainThreadWrite!(
								State.Outputs,
								Append(RunID.clone(), Normalized.clone())
							);
						},

						"messages" => {
							NormalizeTestUpdate(&mut Normalized, Update);

							crate::MainThreadWrite!(
								State.Messages,
								Append(RunID.clone(), Normalized.clone())
							);
						},

						"tests" => {
							let mut NormalizedTests:Vec<Value> = Vec::new();

							if let Some(Tests) =
								Update.get("tests").and_then(Value::as_array)
							{
								for Test in Tests {
									// Upstream `ITestItem.Serialized` spells
									// the id `extId`; accept the legacy aliases
									// too.
									let TestID = ReadTextField(
										Test,
										&["extId", "extID", "id", "testID"],
									);

									if !TestID.is_empty() {
										let mut Stored = Test.clone();

										if let Some(Object) =
											Stored.as_object_mut()
										{
											Object.insert(
												"controllerID".to_string(),
												json!(ControllerID),
											);

											Object.insert(
												"extId".to_string(),
												json!(TestID),
											);

											Object.insert(
												"extID".to_string(),
												json!(TestID),
											);
										}

										crate::MainThreadWrite!(
											State.Items,
											Insert(TestID, Stored.clone())
										);

										NormalizedTests.push(Stored);
									}
								}
							}

							if let Some(Object) = Normalized.as_object_mut() {
								Object.insert(
									"tests".to_string(),
									Value::Array(NormalizedTests),
								);
							}
						},

						"markRetired" => {
							if let Some(TestIDs) =
								Update.get("testIDs").and_then(Value::as_array)
							{
								for TestID in TestIDs {
									let Key = KeyText(TestID);

									if !Key.is_empty() {
										crate::MainThreadWrite!(
											State.Retired,
											Insert(Key, json!(true))
										);
									}
								}
							}
						},

						_ => {},
					}

					NormalizedUpdates.push(Normalized);
				}

				let _ = crate::IPC::SkyEmit::LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					"sky://tests/run-updated",
					json!({
						"controllerID": ControllerID,
						"runId": RunID,
						"updates": NormalizedUpdates,
					}),
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadTesting",
					),
				)
			})
		},

		"appendOutputToRun" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Testing;

				let RunID = KeyAt(&Parameters, 0);

				let TaskID = ValueAt(&Parameters, 1);

				let Output = ValueAt(&Parameters, 2);

				let Location = ValueAt(&Parameters, 3);

				let TestID = ValueAt(&Parameters, 4);

				if !RunID.is_empty() {
					let Update = json!({
						"location": Location,
						"output": Output,
						"taskId": TaskID,
						"testID": TestID,
						"type": "output",
					});

					crate::MainThreadWrite!(
						State.Outputs,
						Append(RunID.clone(), Update.clone())
					);

					let ControllerID = State
						.Runs
						.Get(&RunID)
						.and_then(|Run| Run.get("controllerID").cloned())
						.unwrap_or(Value::Null);

					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,
						"sky://tests/run-updated",
						json!({
							"controllerID": ControllerID,
							"runId": RunID,
							"updates": [Update],
						}),
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadTesting",
					),
				)
			})
		},

		"appendCoverage" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Testing;

				let RunID = KeyAt(&Parameters, 0);

				let TaskID = ValueAt(&Parameters, 1);

				let Coverage = ValueAt(&Parameters, 2);

				if !RunID.is_empty() {
					crate::MainThreadWrite!(
						State.Coverage,
						Append(
							RunID.clone(),
							json!({
								"coverage": Coverage,
								"taskId": TaskID,
							}),
						)
					);

					let ControllerID = State
						.Runs
						.Get(&RunID)
						.and_then(|Run| Run.get("controllerID").cloned())
						.unwrap_or(Value::Null);

					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,
						"sky://tests/coverage",
						json!({
							"controllerID": ControllerID,
							"coverage": Coverage,
							"runId": RunID,
							"taskId": TaskID,
						}),
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadTesting",
					),
				)
			})
		},

		"appendTestMessagesInRun" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Testing;

				let RunID = KeyAt(&Parameters, 0);

				let TaskID = ValueAt(&Parameters, 1);

				let TestID = ValueAt(&Parameters, 2);

				let Messages = ValueAt(&Parameters, 3);

				if !RunID.is_empty() {
					let Update = json!({
						"messages": Messages,
						"taskId": TaskID,
						"testID": TestID,
						"type": "messages",
					});

					crate::MainThreadWrite!(
						State.Messages,
						Append(RunID.clone(), Update.clone())
					);

					let ControllerID = State
						.Runs
						.Get(&RunID)
						.and_then(|Run| Run.get("controllerID").cloned())
						.unwrap_or(Value::Null);

					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,
						"sky://tests/run-updated",
						json!({
							"controllerID": ControllerID,
							"runId": RunID,
							"updates": [Update],
						}),
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadTesting",
					),
				)
			})
		},

		"updateTestStateInRun" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Testing;

				let RunID = KeyAt(&Parameters, 0);

				let TaskID = ValueAt(&Parameters, 1);

				let TestID = KeyAt(&Parameters, 2);

				let TestState = ValueAt(&Parameters, 3);

				let Duration = ValueAt(&Parameters, 4);

				let TestStateValue = TestState.as_u64().unwrap_or(0);

				if !RunID.is_empty() && !TestID.is_empty() {
					let TestIDForUpdate = TestID.clone();

					let TaskIDForUpdate = TaskID.clone();

					let DurationForUpdate = Duration.clone();

					crate::MainThreadWrite!(
						State.Runs,
						UpdateEntry(&RunID, move |Run| {
							let Results = Run
								.entry("results".to_string())
								.or_insert_with(|| json!({}));

							if let Some(Object) = Results.as_object_mut() {
								Object.insert(
									TestIDForUpdate.clone(),
									json!({
										"duration": DurationForUpdate,
										"state": TestStateValue,
										"taskId": TaskIDForUpdate,
										"testID": TestIDForUpdate,
									}),
								);
							}
						})
					);

					let ControllerID = State
						.Runs
						.Get(&RunID)
						.and_then(|Run| Run.get("controllerID").cloned())
						.unwrap_or(Value::Null);

					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,
						"sky://tests/result",
						json!({
							"controllerID": ControllerID,
							"duration": Duration,
							"runId": RunID,
							"state": TestStateValue,
							"stateName": StateName(TestStateValue),
							"taskId": TaskID,
							"testID": TestID,
						}),
					);

					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,
						"sky://tests/run-updated",
						json!({
							"controllerID": ControllerID,
							"runId": RunID,
							"updates": [{
								"duration": Duration,
								"state": TestStateValue,
								"taskId": TaskID,
								"testID": TestID,
								"type": "state",
							}],
						}),
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadTesting",
					),
				)
			})
		},

		"addTestsToRun" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Testing;

				let ControllerID = KeyAt(&Parameters, 0);

				let RunID = KeyAt(&Parameters, 1);

				let Tests = ValueAt(&Parameters, 2);

				let Items = Tests
					.as_array()
					.cloned()
					.or_else(|| {
						Tests.get("tests").and_then(Value::as_array).cloned()
					})
					.unwrap_or_default();

				let ControllerID = if ControllerID.is_empty() {
					State
						.Runs
						.Get(&RunID)
						.and_then(|Run| {
							Run.get("controllerID")
								.and_then(Value::as_str)
								.map(str::to_string)
						})
						.unwrap_or_default()
				} else {
					ControllerID
				};

				let mut StoredItems:Vec<Value> = Vec::new();

				for Test in &Items {
					let TestID = ReadTextField(
						Test,
						&["extId", "extID", "id", "testID"],
					);

					if !TestID.is_empty() {
						let mut Stored = Test.clone();

						if let Some(Object) = Stored.as_object_mut() {
							if !ControllerID.is_empty() {
								Object
									.entry("controllerID".to_string())
									.or_insert_with(|| json!(ControllerID));
							}

							Object.insert("extId".to_string(), json!(TestID));

							Object.insert("extID".to_string(), json!(TestID));
						}

						crate::MainThreadWrite!(
							State.Items,
							Insert(TestID, Stored.clone())
						);

						StoredItems.push(Stored);
					}
				}

				if !RunID.is_empty() {
					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,
						"sky://tests/run-updated",
						json!({
							"controllerID": ControllerID,
							"runId": RunID,
							"updates": [{
								"tests": StoredItems,
								"type": "tests",
							}],
						}),
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadTesting",
					),
				)
			})
		},

		"markTestRetired" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Testing;

				let TestIDs = ValueAt(&Parameters, 0);

				let Keys:Vec<String> = match &TestIDs {
					Value::Array(Array) => Array.iter().map(KeyText).collect(),

					Value::Null => Vec::new(),

					Other => vec![KeyText(Other)],
				};

				for Key in Keys {
					if !Key.is_empty() {
						crate::MainThreadWrite!(
							State.Retired,
							Insert(Key, json!(true))
						);
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadTesting",
					),
				)
			})
		},

		"publishDiff" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Testing;

				let ControllerID = KeyAt(&Parameters, 0);

				if !ControllerID.is_empty() {
					let Diff = ValueAt(&Parameters, 1);

					// Accumulate every published batch per controller (vanilla
					// MainThreadTesting keeps the workbench collection, whose
					// reviver diff is the whole tree). The accumulated ops feed
					// the full reviver batch sent by `subscribeToDiffs`.
					let Incoming = Diff.as_array().cloned().unwrap_or_default();

					let mut Accumulated = match State.Diffs.Get(&ControllerID) {
						Some(Value::Array(Batch)) => Batch,

						_ => Vec::new(),
					};

					Accumulated.extend(Incoming);

					crate::MainThreadWrite!(
						State.Diffs,
						Insert(ControllerID.clone(), Value::Array(Accumulated),)
					);

					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,
						"sky://tests/diff",
						json!({
							"controllerID": ControllerID,
							"diff": Diff,
						}),
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadTesting",
					),
				)
			})
		},

		"subscribeToDiffs" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Testing;

				crate::MainThreadWrite!(
					State.DiffSubscribers,
					Insert("active".to_string(), json!(true))
				);

				let mut Diff:Vec<Value> = Vec::new();

				// Full reviver batch, mirroring the workbench
				// `MainThreadTestCollection.getReviverDiff()`: start with
				// `IncrementPendingExtHosts` and Add ops for every test item
				// Mountain holds, then replay every stored `publishDiff` batch
				// in publish order (removals/updates included).
				Diff.push(json!({ "amount": 0, "op": 4 }));

				for Key in State.Items.Keys() {
					let Some(Item) = State.Items.Get(&Key) else {
						continue;
					};

					let TestID = ReadTextField(
						&Item,
						&["extId", "extID", "id", "testID"],
					);

					let TestID =
						if TestID.is_empty() { Key.clone() } else { TestID };

					let Label = Item
						.get("label")
						.and_then(Value::as_str)
						.unwrap_or(TestID.as_str())
						.to_string();

					Diff.push(json!({
						"item": {
							"expand": Item
								.get("expand")
								.and_then(Value::as_u64)
								.unwrap_or(0),
							"item": {
								"busy": Item
									.get("busy")
									.and_then(Value::as_bool)
									.unwrap_or(false),
								"children": Value::Null,
								"description": Item
									.get("description")
									.cloned()
									.unwrap_or(Value::Null),
								"error": Item
									.get("error")
									.cloned()
									.unwrap_or(Value::Null),
								"extId": TestID,
								"extID": TestID,
								"label": Label,
								"range": Item
									.get("range")
									.cloned()
									.unwrap_or(Value::Null),
								"sortText": Item
									.get("sortText")
									.cloned()
									.unwrap_or(Value::Null),
								"tags": Item
									.get("tags")
									.cloned()
									.unwrap_or_else(|| json!([])),
								"uri": Item
									.get("uri")
									.or_else(|| Item.get("resource"))
									.cloned()
									.unwrap_or(Value::Null),
							},
						},
						"op": 0,
					}));
				}

				for Key in State.Diffs.Keys() {
					if let Some(Value::Array(Batch)) = State.Diffs.Get(&Key) {
						Diff.extend(Batch);
					}
				}

				let _ = run_time
					.Environment
					.SendTestingNotification("acceptDiff", json!([Diff]))
					.await;

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadTesting",
					),
				)
			})
		},

		"unsubscribeFromDiffs" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Testing;

				crate::MainThreadWrite!(
					State.DiffSubscribers,
					Insert("active".to_string(), json!(false))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadTesting",
					),
				)
			})
		},

		"getCoverageDetails" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Testing;

				let RunID = KeyAt(&Parameters, 0);

				let TaskArg = ValueAt(&Parameters, 1);

				let URIArg = ValueAt(&Parameters, 2);

				let URI = KeyText(&URIArg);

				let Some(Coverage) = State.Coverage.Get(&RunID) else {
					return Ok(json!([]));
				};

				let TaskID = KeyText(&TaskArg);

				let TaskIndex = TaskArg.as_u64().map(|Number| Number as usize);

				let mut Details:Vec<Value> = Vec::new();

				if let Some(Array) = Coverage.as_array() {
					for (Index, Entry) in Array.iter().enumerate() {
						// Vanilla `$getCoverageDetails(resultId, taskIndex,
						// uri)` addresses the task by index; accept a task id
						// string as well for legacy senders.
						let SameTask = match TaskIndex {
							Some(Wanted) => Index == Wanted,

							None => {
								TaskID.is_empty()
									|| Entry
										.get("taskId")
										.map(KeyText)
										.map(|Text| Text == TaskID)
										.unwrap_or(true)
							},
						};

						if !SameTask {
							continue;
						}

						let Coverage = Entry
							.get("coverage")
							.cloned()
							.unwrap_or(Value::Null);

						let Matches = if URI.is_empty() {
							true
						} else {
							let StoredURI = Coverage
								.get("uri")
								.cloned()
								.unwrap_or(Value::Null);

							// Compare the external form, or the path/authority
							// components when the two sides cached different
							// URI spellings.
							KeyText(&StoredURI) == URI
								|| (StoredURI.get("path").is_some()
									&& StoredURI.get("path")
										== URIArg.get("path"))
								|| (StoredURI.get("external").is_some()
									&& StoredURI.get("external")
										== URIArg.get("external"))
						};

						if Matches {
							// The real detailed coverage lives in the ext host
							// (`runTracker.publishedCoverage`), keyed by the
							// coverage id stored with `$appendCoverage`. Pull
							// it through `ExtHostTesting.$getCoverageDetails`.
							let CoverageID = Coverage
								.get("id")
								.and_then(Value::as_str)
								.unwrap_or("")
								.to_string();

							let mut Pulled = false;

							if !CoverageID.is_empty() {
								if let Ok(Value::Array(Items)) = ProxyCocoon(
									&run_time,
									IPCTarget::Enum::ExtHostTesting,
									"getCoverageDetails",
									json!([CoverageID, Value::Null,]),
									15000,
								)
								.await
								{
									Details.extend(Items.into_iter());

									Pulled = true;
								}
							}

							if !Pulled {
								if let Some(Detailed) = Coverage
									.get("detailedCoverage")
									.and_then(Value::as_array)
								{
									Details.extend(Detailed.iter().cloned());
								}
							}
						}
					}
				}

				Ok(Value::Array(Details))
			})
		},

		"cancelExtensionTestRun" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Testing;

				let RunRaw = Parameters
					.get("runId")
					.or_else(|| Parameters.get(0))
					.cloned()
					.unwrap_or(Value::Null);

				let TaskRaw = Parameters
					.get("taskId")
					.or_else(|| Parameters.get(1))
					.cloned()
					.unwrap_or(Value::Null);

				let RunID = KeyText(&RunRaw);

				let TaskID = KeyText(&TaskRaw);

				let RunOption =
					if RunID.is_empty() { None } else { Some(RunID.clone()) };

				let TaskOption =
					if TaskID.is_empty() { None } else { Some(TaskID.clone()) };

				// State machine: `RunStarted` -> `Cancelled` (Mountain's run
				// record is finalized and the workbench sees `run-ended`) ->
				// `ResultsPublished` (`PublishTestRunResults` sends the stored
				// results once). An unknown run id is still forwarded so the
				// ext host can cancel it.
				let Notified = run_time
					.Environment
					.SendTestingNotification(
						"cancelExtensionTestRun",
						json!([
							RunOption
								.clone()
								.map(Value::String)
								.unwrap_or(Value::Null),
							TaskOption
								.clone()
								.map(Value::String)
								.unwrap_or(Value::Null),
						]),
					)
					.await;

				let Targets:Vec<String> = match &RunOption {
					Some(RunKey) => vec![RunKey.clone()],

					None => {
						State
							.Runs
							.Keys()
							.into_iter()
							.filter(|Key| {
								State
									.Runs
									.Get(Key)
									.map(|Run| {
										let Status = Run
											.get("status")
											.and_then(Value::as_str)
											.unwrap_or("");

										Run.get("finishedAt").is_none()
											&& !matches!(
												Status,
												"passed"
													| "failed"
													| "skipped"
													| "errored"
													| "cancelled"
											)
									})
									.unwrap_or(false)
							})
							.collect()
					},
				};

				let mut Cancelled:Vec<String> = Vec::new();

				for RunKey in Targets {
					let Some(Run) = State.Runs.Get(&RunKey) else {
						continue;
					};

					let ControllerID = Run
						.get("controllerID")
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string();

					let Results = Run
						.get("results")
						.cloned()
						.unwrap_or_else(|| json!({}));

					let CancelledAt = NowMillis();

					crate::MainThreadWrite!(
						State.Runs,
						Update(&RunKey, move |Entry| {
							if let Some(Object) = Entry.as_object_mut() {
								Object.insert(
									"cancelledAt".to_string(),
									json!(CancelledAt),
								);

								Object.insert(
									"finishedAt".to_string(),
									json!(CancelledAt),
								);

								Object.insert(
									"phase".to_string(),
									json!("Cancelled"),
								);

								Object.insert(
									"status".to_string(),
									json!("cancelled"),
								);
							}
						})
					);

					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,
						"sky://tests/run-ended",
						json!({
							"controllerID": ControllerID,
							"results": Results,
							"runId": RunKey,
							"status": "cancelled",
						}),
					);

					#[cfg(not(feature = "ReactorTestProvider"))]
					let _ = {
						run_time
							.Environment
							.ApplicationState
							.TestProviderState
							.write()
							.ActiveRuns
							.remove(&RunKey);
					};

					#[cfg(feature = "ReactorTestProvider")]
					let _ = {
						let ProviderState = run_time
							.Environment
							.ApplicationState
							.TestProviderState
							.read()
							.Handle
							.clone();

						ProviderState.RemoveRun(&RunKey).await;
					};

					let _ = run_time
						.Environment
						.PublishTestRunResults(&RunKey)
						.await;

					Cancelled.push(RunKey);
				}

				if !Cancelled.is_empty() {
					run_time.Environment.RetainFinishedRunsAndDispose().await;
				}

				Ok(json!({
					"cancelled": Cancelled,
					"notified": Notified,
					"runId": RunOption,
					"taskId": TaskOption,
				}))
			})
		},

		_ => None,
	}
}

/// Reads the first non-empty text-ish field from `Value` using `Keys`.
fn ReadTextField(Value:&Value, Keys:&[&str]) -> String {
	for Key in Keys {
		if let Some(Field) = Value.get(*Key) {
			let Text = KeyText(Field);

			if !Text.is_empty() {
				return Text;
			}
		}
	}

	String::new()
}

/// Normalizes `testId`/`testID` and `taskId`/`taskID` on one run update.
fn NormalizeTestUpdate(Normalized:&mut Value, Update:&Value) {
	let TestID = ReadTextField(Update, &["testId", "testID", "id"]);

	let TaskID = ReadTextField(Update, &["taskId", "taskID"]);

	if let Some(Object) = Normalized.as_object_mut() {
		if !TestID.is_empty() {
			Object.insert("testId".to_string(), json!(TestID.clone()));

			Object.insert("testID".to_string(), json!(TestID));
		}

		if !TaskID.is_empty() {
			Object.insert("taskId".to_string(), json!(TaskID));
		}
	}
}

use Common::IPC::DTO::Target as IPCTarget;
use serde_json::{Value, json};
use tauri::{Emitter, Runtime};

use crate::{
	Environment::TestProvider::{
		Helpers::RunStatusFromResults::Fn as RunStatusFromResults,
		TestControllerState,
	},
	Track::Effect::{
		CreateEffectForRequest::Utilities::Proxy::ProxyCocoon,
		MappedEffectType::MappedEffect::Type as MappedEffect,
	},
};
use super::{
	super::super::Utilities::{
		KeyAt::Fn as KeyAt,
		KeyText::Fn as KeyText,
		NowMillis::Fn as NowMillis,
		ValueAt::Fn as ValueAt,
	},
	StateName::Fn as StateName,
};
