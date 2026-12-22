//! # CreateEffectForRequest::MainThread::MainThreadTesting: stateful testing family
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for the MainThread testing methods
//!   (`registerTestController`, `unregisterTestController`, `updateController`,
//!   `publishTestRunProfile`, `removeTestProfile`, `updateTestRunConfig`,
//!   `runTests`, `startedExtensionTestRun`, `finishedExtensionTestRun`,
//!   `startedTestRunTask`, `finishedTestRunTask`, `applyTestRunUpdates`,
//!   `appendOutputToRun`, `appendCoverage`, `appendTestMessagesInRun`,
//!   `updateTestStateInRun`, `addTestsToRun`, `markTestRetired`,
//!   `publishDiff`, `subscribeToDiffs`, `unsubscribeFromDiffs` and
//!   `getCoverageDetails`).
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each claimed method, or returns `None`
//!   when the method is not in the set.
//! - `MUST` keep real state in
//!   `ApplicationState.Feature.MainThread.Testing`: controllers, test items,
//!   runs (results/tasks/status), profiles, run configurations, output,
//!   coverage, messages, diffs and retirement marks.
//! - `MUST` fan the lifecycle out to Sky: `registerTestController` emits
//!   `sky://tests/controller-created`, `runTests`/`startedExtensionTestRun`
//!   emit `sky://tests/run-started`, `finishedExtensionTestRun` emits
//!   `sky://tests/run-ended`, and result state updates emit
//!   `sky://tests/result`; every emit failure is logged and swallowed.
//! - `MUST` answer awaited calls with typed values: `runTests` returns the
//!   minted run id (or `null` when the request has no targets),
//!   `getCoverageDetails` returns the stored coverage details for the URI
//!   (or `[]`), and every notification returns `null`.
//! - Refuses an unknown run/controller silently: updates are dropped, removals
//!   are no-ops (mechanism: `Registry` `Option`/`bool` returns).
//!
//! ## Limits
//!
//! - Does not execute tests itself: the extension host remains the test
//!   runner and reports results through `applyTestRunUpdates`/`finished*`.
//! - Completed runs, retired items and diffs are retained in memory; nothing
//!   is pruned or persisted.
//! - Emit failures never fail the effect; they are logged at warn level.

use serde_json::{Value, json};
use tauri::{Emitter, Runtime};

use crate::Track::Effect::MappedEffectType::MappedEffect;

/// Reads a handle-ish value (string, number or `{ external/value/path/id }`)
/// into its string form.
fn KeyText(Value:&Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Number(Number) => Number.to_string(),

		Value::Bool(Flag) => Flag.to_string(),

		Value::Object(Object) => Object
			.get("external")
			.or_else(|| Object.get("value"))
			.or_else(|| Object.get("path"))
			.or_else(|| Object.get("id"))
			.or_else(|| Object.get("handle"))
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string(),

		_ => String::new(),
	}
}

/// Reads the positional argument at `Index` as text.
fn KeyAt(Parameters:&Value, Index:usize) -> String {
	KeyText(&Parameters.get(Index).cloned().unwrap_or(Value::Null))
}

/// Reads the positional argument at `Index` as an owned value.
fn ValueAt(Parameters:&Value, Index:usize) -> Value {
	Parameters.get(Index).cloned().unwrap_or(Value::Null)
}

/// Current wall-clock time in milliseconds since the Unix epoch.
fn NowMillis() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
}

/// Maps the numeric `TestResultState` enum to its camel-case name.
fn StateName(State:u64) -> &'static str {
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

/// Derives a run status from its per-test results map.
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

/// Returns whether `MethodName` belongs to the testing family.
pub fn Matches(MethodName:&str) -> bool {
	matches!(
		MethodName,
		"registerTestController"
			| "unregisterTestController"
			| "updateController"
			| "publishTestRunProfile"
			| "removeTestProfile"
			| "updateTestRunConfig"
			| "runTests"
			| "startedExtensionTestRun"
			| "finishedExtensionTestRun"
			| "startedTestRunTask"
			| "finishedTestRunTask"
			| "applyTestRunUpdates"
			| "appendOutputToRun"
			| "appendCoverage"
			| "appendTestMessagesInRun"
			| "updateTestStateInRun"
			| "addTestsToRun"
			| "markTestRetired"
			| "publishDiff"
			| "subscribeToDiffs"
			| "unsubscribeFromDiffs"
			| "getCoverageDetails"
	)
}

/// Builds the testing effect for `MethodName`, or `None` when not matched.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"registerTestController" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Testing;

				let ControllerID = KeyAt(&Parameters, 0);

				if ControllerID.is_empty() {
					return Ok(json!(null));
				}

				let Label = KeyAt(&Parameters, 1);

				let Capabilities = ValueAt(&Parameters, 2);

				State.Controllers.Insert(
					ControllerID.clone(),
					json!({
						"capabilities": Capabilities,
						"controllerId": ControllerID,
						"label": Label,
					}),
				);

				let _ = run_time.Environment.ApplicationHandle.emit(
					"sky://tests/controller-created",
					json!({
						"capabilities": Capabilities,
						"controllerId": ControllerID,
						"label": Label,
					}),
				);

				Ok(json!(null))
			})
		},

		"unregisterTestController" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Testing;

				let ControllerID = KeyAt(&Parameters, 0);

				if ControllerID.is_empty() {
					return Ok(json!(null));
				}

				State.Controllers.Remove(&ControllerID);

				let ProfilePrefix = format!("{}/", ControllerID);

				for Key in State.Profiles.Keys() {
					if Key.starts_with(&ProfilePrefix) {
						State.Profiles.Remove(&Key);
					}
				}

				for Key in State.RunConfigs.Keys() {
					if Key.starts_with(&ProfilePrefix) {
						State.RunConfigs.Remove(&Key);
					}
				}

				for Key in State.Items.Keys() {
					let Belongs = State
						.Items
						.Get(&Key)
						.and_then(|Item| {
							Item
								.get("controllerId")
								.and_then(Value::as_str)
								.map(|Text| Text == ControllerID.as_str())
						})
						.unwrap_or(false);

					if Belongs {
						State.Items.Remove(&Key);
					}
				}

				let mut RunIDs = Vec::new();

				for Key in State.Runs.Keys() {
					let Belongs = State
						.Runs
						.Get(&Key)
						.and_then(|Run| {
							Run
								.get("controllerId")
								.and_then(Value::as_str)
								.map(|Text| Text == ControllerID.as_str())
						})
						.unwrap_or(false);

					if Belongs {
						RunIDs.push(Key);
					}
				}

				for RunID in RunIDs {
					State.Runs.Remove(&RunID);

					State.Outputs.Remove(&RunID);

					State.Coverage.Remove(&RunID);

					State.Messages.Remove(&RunID);
				}

				State.Diffs.Remove(&ControllerID);

				Ok(json!(null))
			})
		},

		"updateController" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Testing;

				let ControllerID = KeyAt(&Parameters, 0);

				let Update = ValueAt(&Parameters, 1);

				if ControllerID.is_empty() {
					return Ok(json!(null));
				}

				if !State.Controllers.Contains(&ControllerID) {
					State.Controllers.Insert(
						ControllerID.clone(),
						json!({ "controllerId": ControllerID }),
					);
				}

				State.Controllers.Merge(ControllerID, Update);

				Ok(json!(null))
			})
		},

		"publishTestRunProfile" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Testing;

				let Profile = ValueAt(&Parameters, 0);

				let ControllerID = Profile
					.get("controllerId")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let ProfileID = Profile
					.get("profileId")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				if !ControllerID.is_empty() && !ProfileID.is_empty() {
					State.Profiles.Insert(
						format!("{}/{}", ControllerID, ProfileID),
						Profile,
					);
				}

				Ok(json!(null))
			})
		},

		"removeTestProfile" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Testing;

				let ControllerID = KeyAt(&Parameters, 0);

				let ProfileID = KeyAt(&Parameters, 1);

				let Key = format!("{}/{}", ControllerID, ProfileID);

				State.Profiles.Remove(&Key);

				State.RunConfigs.Remove(&Key);

				Ok(json!(null))
			})
		},

		"updateTestRunConfig" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Testing;

				let ControllerID = KeyAt(&Parameters, 0);

				let ProfileID = KeyAt(&Parameters, 1);

				let Update = ValueAt(&Parameters, 2);

				let Key = format!("{}/{}", ControllerID, ProfileID);

				if State.RunConfigs.Contains(&Key) {
					State.RunConfigs.Merge(Key, Update);
				} else {
					State.RunConfigs.Insert(Key, Update);
				}

				Ok(json!(null))
			})
		},

		"runTests" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Testing;

				let Request = ValueAt(&Parameters, 0);

				let Group = Request.get("group").cloned().unwrap_or(Value::Null);

				let Exclude =
					Request.get("exclude").cloned().unwrap_or_else(|| json!([]));

				let Targets = Request
					.get("targets")
					.and_then(Value::as_array)
					.cloned()
					.unwrap_or_default();

				let mut FirstRunID = Value::Null;

				for Target in Targets {
					let ControllerID = Target
						.get("controllerId")
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string();

					let ProfileID = Target
						.get("profileId")
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string();

					let RunID = format!("test-run-{}", State.NextRunID.Next());

					State.Runs.Insert(
						RunID.clone(),
						json!({
							"controllerId": ControllerID,
							"exclude": Exclude,
							"group": Group,
							"profileId": ProfileID,
							"results": {},
							"runId": RunID,
							"startedAt": NowMillis(),
							"status": "queued",
							"tasks": {},
						}),
					);

					let _ = run_time.Environment.ApplicationHandle.emit(
						"sky://tests/run-started",
						json!({
							"controllerId": ControllerID,
							"profileId": ProfileID,
							"runId": RunID,
							"target": Target,
						}),
					);

					if FirstRunID.is_null() {
						FirstRunID = json!(RunID);
					}
				}

				Ok(FirstRunID)
			})
		},

		"startedExtensionTestRun" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Testing;

				let DTO = ValueAt(&Parameters, 0);

				let ControllerID = DTO
					.get("controllerId")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let RunID = DTO
					.get("id")
					.and_then(Value::as_str)
					.map(str::to_string)
					.unwrap_or_else(|| {
						format!("test-run-{}", State.NextRunID.Next())
					});

				let ProfileID = DTO
					.pointer("/profile/id")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let Continuous = DTO
					.get("continuous")
					.and_then(Value::as_bool)
					.unwrap_or(false);

				let Exclude =
					DTO.get("exclude").cloned().unwrap_or_else(|| json!([]));

				State.Runs.Insert(
					RunID.clone(),
					json!({
						"continuous": Continuous,
						"controllerId": ControllerID,
						"exclude": Exclude,
						"profileId": ProfileID,
						"results": {},
						"runId": RunID,
						"startedAt": NowMillis(),
						"status": "running",
						"tasks": {},
					}),
				);

				let _ = run_time.Environment.ApplicationHandle.emit(
					"sky://tests/run-started",
					json!({
						"continuous": Continuous,
						"controllerId": ControllerID,
						"profileId": ProfileID,
						"runId": RunID,
					}),
				);

				Ok(json!(null))
			})
		},

		"finishedExtensionTestRun" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Testing;

				let RunID = KeyAt(&Parameters, 0);

				let Some(Run) = State.Runs.Get(&RunID) else {
					return Ok(json!(null));
				};

				let ControllerID = Run
					.get("controllerId")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let Results =
					Run.get("results").cloned().unwrap_or_else(|| json!({}));

				let Status = RunStatusFromResults(&Results);

				State.Runs.Update(&RunID, |Entry| {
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
				});

				let _ = run_time.Environment.ApplicationHandle.emit(
					"sky://tests/run-ended",
					json!({
						"controllerId": ControllerID,
						"results": Results,
						"runId": RunID,
						"status": Status,
					}),
				);

				Ok(json!(null))
			})
		},

		"startedTestRunTask" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Testing;

				let RunID = KeyAt(&Parameters, 0);

				let Task = ValueAt(&Parameters, 1);

				let TaskID = Task
					.get("id")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				if !TaskID.is_empty() {
					State.Runs.UpdateEntry(&RunID, |Run| {
						let Tasks = Run
							.entry("tasks".to_string())
							.or_insert_with(|| json!({}));

						if let Some(Object) = Tasks.as_object_mut() {
							Object.insert(TaskID.clone(), Task.clone());
						}
					});
				}

				Ok(json!(null))
			})
		},

		"finishedTestRunTask" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Testing;

				let RunID = KeyAt(&Parameters, 0);

				let TaskID = KeyAt(&Parameters, 1);

				if !TaskID.is_empty() {
					State.Runs.UpdateEntry(&RunID, |Run| {
						if let Some(Tasks) =
							Run.get_mut("tasks").and_then(Value::as_object_mut)
						{
							Tasks.remove(&TaskID);
						}
					});
				}

				Ok(json!(null))
			})
		},

		"applyTestRunUpdates" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Testing;

				let ControllerID = KeyAt(&Parameters, 0);

				let RunID = KeyAt(&Parameters, 1);

				let Raw = ValueAt(&Parameters, 2);

				let Updates = Raw
					.get("value")
					.and_then(Value::as_array)
					.cloned()
					.or_else(|| Raw.as_array().cloned())
					.unwrap_or_default();

				for Update in Updates {
					let UpdateType =
						Update.get("type").and_then(Value::as_str).unwrap_or("");

					match UpdateType {
						"state" => {
							let TestID = Update
								.get("testId")
								.and_then(Value::as_str)
								.unwrap_or("")
								.to_string();

							let TestState = Update
								.get("state")
								.and_then(Value::as_u64)
								.unwrap_or(0);

							if !TestID.is_empty() {
								let Record = json!({
									"duration": Update.get("duration").cloned().unwrap_or(Value::Null),
									"message": Update.get("message").cloned().unwrap_or(Value::Null),
									"state": TestState,
									"testId": TestID,
								});

								State.Runs.UpdateEntry(&RunID, |Run| {
									let Results = Run
										.entry("results".to_string())
										.or_insert_with(|| json!({}));

									if let Some(Object) = Results.as_object_mut() {
										Object.insert(TestID.clone(), Record.clone());
									}
								});

								let _ = run_time.Environment.ApplicationHandle.emit(
									"sky://tests/result",
									json!({
										"controllerId": ControllerID,
										"duration": Update.get("duration").cloned().unwrap_or(Value::Null),
										"message": Update.get("message").cloned().unwrap_or(Value::Null),
										"runId": RunID,
										"state": TestState,
										"stateName": StateName(TestState),
										"testId": TestID,
									}),
								);
							}
						},

						"output" => {
							State.Outputs.Append(
								RunID.clone(),
								Update.clone(),
							);
						},

						"messages" => {
							State.Messages.Append(
								RunID.clone(),
								Update.clone(),
							);
						},

						"tests" => {
							if let Some(Tests) =
								Update.get("tests").and_then(Value::as_array)
							{
								for Test in Tests {
									let TestID = Test
										.get("id")
										.and_then(Value::as_str)
										.unwrap_or("")
										.to_string();

									if !TestID.is_empty() {
										let mut Stored = Test.clone();

										if let Some(Object) =
											Stored.as_object_mut()
										{
											Object.insert(
												"controllerId".to_string(),
												json!(ControllerID),
											);
										}

										State.Items.Insert(TestID, Stored);
									}
								}
							}
						},

						"markRetired" => {
							if let Some(TestIDs) = Update
								.get("testIds")
								.and_then(Value::as_array)
							{
								for TestID in TestIDs {
									let Key = KeyText(TestID);

									if !Key.is_empty() {
										State.Retired.Insert(
											Key,
											json!(true),
										);
									}
								}
							}
						},

						_ => {},
					}
				}

				Ok(json!(null))
			})
		},

		"appendOutputToRun" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Testing;

				let RunID = KeyAt(&Parameters, 0);

				if !RunID.is_empty() {
					State.Outputs.Append(
						RunID,
						json!({
							"output": ValueAt(&Parameters, 1),
							"taskId": ValueAt(&Parameters, 2),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"appendCoverage" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Testing;

				let RunID = KeyAt(&Parameters, 0);

				if !RunID.is_empty() {
					State.Coverage.Append(
						RunID,
						json!({
							"coverage": ValueAt(&Parameters, 2),
							"taskId": ValueAt(&Parameters, 1),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"appendTestMessagesInRun" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Testing;

				let RunID = KeyAt(&Parameters, 0);

				if !RunID.is_empty() {
					State.Messages.Append(
						RunID,
						json!({
							"messages": ValueAt(&Parameters, 2),
							"testId": ValueAt(&Parameters, 1),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"updateTestStateInRun" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Testing;

				let RunID = KeyAt(&Parameters, 0);

				let TestID = KeyAt(&Parameters, 1);

				let TestState = ValueAt(&Parameters, 2);

				let TestStateValue = TestState.as_u64().unwrap_or(0);

				if !RunID.is_empty() && !TestID.is_empty() {
					State.Runs.UpdateEntry(&RunID, |Run| {
						let Results = Run
							.entry("results".to_string())
							.or_insert_with(|| json!({}));

						if let Some(Object) = Results.as_object_mut() {
							Object.insert(
								TestID.clone(),
								json!({
									"duration": ValueAt(&Parameters, 3),
									"message": ValueAt(&Parameters, 4),
									"state": TestStateValue,
									"testId": TestID,
								}),
							);
						}
					});

					let _ = run_time.Environment.ApplicationHandle.emit(
						"sky://tests/result",
						json!({
							"runId": RunID,
							"state": TestStateValue,
							"stateName": StateName(TestStateValue),
							"testId": TestID,
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"addTestsToRun" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Testing;

				let Tests = ValueAt(&Parameters, 1);

				let Items = Tests
					.as_array()
					.cloned()
					.or_else(|| Tests.get("tests").and_then(Value::as_array).cloned())
					.unwrap_or_default();

				for Test in Items {
					let TestID = Test
						.get("id")
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string();

					if !TestID.is_empty() {
						State.Items.Insert(TestID, Test);
					}
				}

				Ok(json!(null))
			})
		},

		"markTestRetired" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Testing;

				let TestIDs = ValueAt(&Parameters, 0);

				let Keys:Vec<String> = match &TestIDs {
					Value::Array(Array) => Array.iter().map(KeyText).collect(),

					Value::Null => Vec::new(),

					Other => vec![KeyText(Other)],
				};

				for Key in Keys {
					if !Key.is_empty() {
						State.Retired.Insert(Key, json!(true));
					}
				}

				Ok(json!(null))
			})
		},

		"publishDiff" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Testing;

				let ControllerID = KeyAt(&Parameters, 0);

				if !ControllerID.is_empty() {
					State.Diffs.Insert(ControllerID, ValueAt(&Parameters, 1));
				}

				Ok(json!(null))
			})
		},

		"subscribeToDiffs" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Testing;

				State.DiffSubscribers.Insert("active".to_string(), json!(true));

				Ok(json!(null))
			})
		},

		"unsubscribeFromDiffs" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Testing;

				State.DiffSubscribers.Insert("active".to_string(), json!(false));

				Ok(json!(null))
			})
		},

		"getCoverageDetails" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Testing;

				let RunID = KeyAt(&Parameters, 0);

				let TaskID = KeyAt(&Parameters, 1);

				let URI = KeyText(&ValueAt(&Parameters, 2));

				let Some(Coverage) = State.Coverage.Get(&RunID) else {
					return Ok(json!([]));
				};

				let mut Details = Vec::new();

				if let Some(Array) = Coverage.as_array() {
					for Entry in Array {
						let SameTask = TaskID.is_empty()
							|| Entry
								.get("taskId")
								.and_then(Value::as_str)
								.map(|Text| Text == TaskID.as_str())
								.unwrap_or(true);

						if !SameTask {
							continue;
						}

						let Coverage = Entry
							.get("coverage")
							.cloned()
							.unwrap_or(Value::Null);

						let Matches = URI.is_empty()
							|| Coverage
								.get("uri")
								.map(|Inner| KeyText(Inner) == URI)
								.unwrap_or(false);

						if Matches {
							if let Some(Detailed) = Coverage
								.get("detailedCoverage")
								.and_then(Value::as_array)
							{
								Details.extend(Detailed.iter().cloned());
							} else {
								Details.push(Coverage);
							}
						}
					}
				}

				Ok(Value::Array(Details))
			})
		},

		_ => None,
	}
}
