//! # CreateEffectForRequest::MainThread::Families::MainThreadTesting::CreateEffect: testing cancel effect constructor
//!
//! ## Contract
//!
//! - `Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   builds the effect for the one live `MainThread` testing method,
//!   `cancelExtensionTestRun`, and returns `None` for every other method.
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
//! - `MUST` keep real state in `ApplicationState.Feature.MainThread.Testing`
//!   (controllers, items, runs, profiles, coverage, messages, diffs) and the
//!   `Environment::TestProvider` helpers; they remain live for the test
//!   provider and Sky's `InstallTests` bridge.
//! - Every other testing family arm was refused by the generated MainThread
//!   ownership gate (`MountainForward=false`, stock renderer owns the wire
//!   method) and was deleted together with its `Matches` entries and
//!   EffectClaims rows.
//!
//! ## Limits
//!
//! - Does not execute tests itself: the extension host remains the test runner.
//! - Emit failures never fail the effect; they are logged at warn level.
//! - The ext-host callbacks are fire-and-forget notifications; a failed send is
//!   logged and the run stays publishable until a later attempt succeeds.

/// Builds the testing effect for `MethodName`, or `None` when not matched.
pub fn Fn<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {

	match MethodName {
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

use serde_json::{Value, json};

use tauri::Runtime;

use crate::Track::Effect::MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect;

use super::super::super::Utilities::{KeyText::Fn as KeyText, NowMillis::Fn as NowMillis};
