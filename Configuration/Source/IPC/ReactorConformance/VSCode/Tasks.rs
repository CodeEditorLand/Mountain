//! # LibraryMountain::IPC::ReactorConformance::VSCode::Tasks: VS Code task-provider and execution-state oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::Tasks`.
//! - With `ReactorTasks`, exercises the real `Tasks` state against expectations
//!   taken from
//!   `Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/browser/
//!   mainThreadTask.ts` (`$registerTaskProvider`, `$unregisterTaskProvider`,
//!   `$createTaskId`, `$resolveTask`), `workbench/api/common/extHostTask.ts`
//!   (`registerTaskProvider`, `taskExecutions`, `$OnDidEndTask`,
//!   `$onDidStartTaskProcess`, `$onDidEndTaskProcess`),
//!   `workbench/api/common/shared/tasks.ts` (`ITaskDTO`, `ITaskExecutionDTO`,
//!   `ITaskProcessStartedDTO`, `ITaskProcessEndedDTO`) and
//!   `workbench/contrib/tasks/common/tasks.ts` (`TaskEventKind`,
//!   `createTaskIdentifier`), cited per check.
//! - Without `ReactorTasks`, the suite holds one `Unsupported` check naming the
//!   missing feature.
//!
//! ## Limits
//!
//! - VS Code's `MainThreadTask` keeps providers in a `Map` keyed by handle and
//!   the ext host removes a task execution from `_taskExecutions` when its
//!   `End` event arrives. Mountain keeps ended executions readable for a
//!   bounded retention window and prunes them later; the eviction policy is
//!   Mountain bookkeeping, not a VS Code expectation, so it is not asserted
//!   here.
//! - VS Code's execution state machine is expressed as `TaskEventKind` events
//!   (`start`, `active`, `inactive`, `end`, `processStarted`, `processEnded`)
//!   with `TaskProcessStartedDTO.processId` and `TaskProcessEndedDTO.exitCode`.
//!   Mountain stores a JSON object per run id; the checks assert the carried
//!   `pid`, `exitCode`, `taskId` and completion timestamp rather than VS Code
//!   event delivery, which this state does not implement.
//! - VS Code allows several providers for one task type and leaves provider
//!   selection to the task service; Mountain's `ProviderHandleForType` returns
//!   the lowest registered handle. The lookup checks use distinct task types so
//!   the selection policy is not asserted.
//! - Each check uses a fresh `Tasks::default()` and its own run ids, handles
//!   and signatures.

use Reactor::Conformance::{Check, Suite};

/// Builds the `VSCode::Tasks` behavioural suite.
pub fn Fn() -> Suite {
	let Family = "VSCode::Tasks";

	#[cfg(feature = "ReactorTasks")]
	{
		use serde_json::{Value, json};

		use crate::{
			ApplicationState::State::FeatureState::Runtime::Tasks::Struct as TasksState,
			IPC::ReactorConformance::Runtime::Run,
		};
		use super::Check::Fn as Verify;

		let Providers = "VSCode::Tasks::Providers";

		let Executions = "VSCode::Tasks::Executions";

		let Definitions = "VSCode::Tasks::Definitions";

		let Signatures = "VSCode::Tasks::Signatures";

		let mut Checks:Vec<Check> = Vec::new();

		let ProviderEntry =
			|Listed:&[Value], Handle:u32| -> Option<(u64, String)> {
				Listed.iter().find_map(|Provider| {
					if Provider.get("handle").and_then(Value::as_u64)
						== Some(u64::from(Handle))
					{
						Some((
							u64::from(Handle),
							Provider
								.get("type")
								.and_then(Value::as_str)
								.unwrap_or_default()
								.to_string(),
						))
					} else {
						None
					}
				})
			};

		// Oracle: mainThreadTask.ts:470 (`_providers` is a map keyed by the
		// extension-host handle), extHostTask.ts:455 (`_taskExecutions` starts
		// empty) and :504-508 (`taskExecutions` lists that map), and
		// mainThreadTask.ts:582-633 (register/unregister provider by handle). A
		// fresh registry therefore has no providers, no executions, no
		// resolved task definitions and no signature ids.
		Checks.push(Verify(
			"empty-registry-has-no-providers-or-executions",
			Providers,
			Family,
			|| {
				let State = TasksState::default();

				assert!(State.Providers().is_empty());

				assert!(!State.HasProviders());

				assert_eq!(State.ProviderHandleForType("npm"), None);

				assert_eq!(State.Get(1), None);

				assert_eq!(State.GetTask(1), None);

				assert_eq!(State.TaskIDForSignature("missing"), None);
			},
		));

		// Oracle: mainThreadTask.ts:582-624 (`$registerTaskProvider(handle,
		// type)` records the provider under the handle and type passed by the
		// ext host; `_providers.set(handle, ...)` replaces an existing entry
		// for the same handle) and extHostTask.ts:465-483 (each registration
		// carries its type and is removed by handle on dispose).
		Checks.push(Verify(
			"registers-provider-handles-with-types",
			Providers,
			Family,
			|| {
				let State = TasksState::default();

				Run(async {
					State.RegisterProvider(5, "npm").await;

					State.RegisterProvider(2, "shell").await;

					State.RegisterProvider(9, "grunt").await;

					assert!(State.HasProviders());

					let Listed = State.Providers();

					assert_eq!(Listed.len(), 3);

					assert_eq!(
						ProviderEntry(&Listed, 2),
						Some((2, "shell".to_string()))
					);

					assert_eq!(
						ProviderEntry(&Listed, 5),
						Some((5, "npm".to_string()))
					);

					assert_eq!(
						ProviderEntry(&Listed, 9),
						Some((9, "grunt".to_string()))
					);

					assert_eq!(State.ProviderHandleForType("npm"), Some(5));

					assert_eq!(State.ProviderHandleForType("shell"), Some(2));

					assert_eq!(State.ProviderHandleForType("grunt"), Some(9));

					assert_eq!(State.ProviderHandleForType("missing"), None);

					// Registering the same handle again replaces its type
					// rather than adding a second provider.
					State.RegisterProvider(2, "process").await;

					let Listed = State.Providers();

					assert_eq!(Listed.len(), 3);

					assert_eq!(
						ProviderEntry(&Listed, 2),
						Some((2, "process".to_string()))
					);

					assert_eq!(State.ProviderHandleForType("shell"), None);

					assert_eq!(State.ProviderHandleForType("process"), Some(2));
				});
			},
		));

		// Oracle: mainThreadTask.ts:626-633 (`$unregisterTaskProvider(handle)`
		// disposes and deletes only the provider stored under that handle; an
		// absent handle leaves the map unchanged) and extHostTask.ts:473-482
		// (disposing a registration unregisters its handle).
		Checks.push(Verify(
			"unregisters-only-target-handle",
			Providers,
			Family,
			|| {
				let State = TasksState::default();

				Run(async {
					State.RegisterProvider(5, "npm").await;

					State.RegisterProvider(2, "shell").await;

					State.UnregisterProvider(5).await;

					let Listed = State.Providers();

					assert_eq!(Listed.len(), 1);

					assert_eq!(ProviderEntry(&Listed, 5), None);

					assert_eq!(
						ProviderEntry(&Listed, 2),
						Some((2, "shell".to_string()))
					);

					assert_eq!(State.ProviderHandleForType("npm"), None);

					assert_eq!(State.ProviderHandleForType("shell"), Some(2));

					// Unregistering an unknown handle is a no-op.
					State.UnregisterProvider(404).await;

					assert_eq!(State.Providers().len(), 1);

					State.UnregisterProvider(2).await;

					assert!(State.Providers().is_empty());

					assert!(!State.HasProviders());
				});
			},
		));

		// Oracle: shared/tasks.ts:158-171 (`ITaskExecutionDTO.id`,
		// `ITaskProcessStartedDTO { id, processId }`,
		// `ITaskProcessEndedDTO { id, exitCode: number | undefined }`),
		// tasks.ts:1155-1190 (`TaskEventKind.ProcessStarted`, `ProcessEnded`,
		// `Active`, `Inactive`, `End`) and extHostTask.ts:599-617 (process
		// start carries `processId`, process end carries `exitCode`). An
		// execution keeps its run id and task id across state changes;
		// finishing records the exit code (or no exit code when the process
		// ended without one) and a completion timestamp.
		Checks.push(Verify(
			"process-start-state-and-end-exit-code",
			Executions,
			Family,
			|| {
				let State = TasksState::default();

				Run(async {
					State
						.Insert(
							7,
							json!({
								"pid": 4242,
								"state": "running",
								"taskId": "npm: build"
							}),
						)
						.await;

					let Running = State.Get(7).expect("running execution");

					assert_eq!(Running["state"], json!("running"));

					assert_eq!(Running["taskId"], json!("npm: build"));

					assert_eq!(Running["pid"], json!(4242));

					State.SetState(7, "inactive").await;

					let Inactive = State.Get(7).expect("inactive execution");

					assert_eq!(Inactive["state"], json!("inactive"));

					assert_eq!(Inactive["taskId"], json!("npm: build"));

					assert_eq!(Inactive["pid"], json!(4242));

					// Updating an unknown run id does not create an entry.
					State.SetState(404, "inactive").await;

					assert_eq!(State.Get(404), None);

					State.Finish(7, Some(7)).await;

					let Ended = State.Get(7).expect("finished execution");

					assert_ne!(Ended["state"], json!("running"));

					assert_eq!(Ended["exitCode"], json!(7));

					assert_eq!(Ended["taskId"], json!("npm: build"));

					assert!(Ended.get("endedAt").is_some());

					// `exitCode` is optional in VS Code's process-ended DTO.
					State
						.Insert(
							8,
							json!({
								"state": "running",
								"taskId": "tsc: watch"
							}),
						)
						.await;

					State.Finish(8, None).await;

					let Ended =
						State.Get(8).expect("finished execution without code");

					assert_ne!(Ended["state"], json!("running"));

					assert!(Ended.get("endedAt").is_some());

					assert!(Ended.get("exitCode").map_or(true, Value::is_null));
				});
			},
		));

		// Oracle: mainThreadTask.ts:526-531 (`TaskEventKind.End` forwards
		// `$OnDidEndTask(TaskExecutionDTO.from(task.getTaskExecution()))`) and
		// extHostTask.ts:569-593 (`$OnDidEndTask` removes the execution with
		// that id from `_taskExecutions` while other executions stay listed).
		Checks.push(Verify(
			"remove-drops-only-that-execution",
			Executions,
			Family,
			|| {
				let State = TasksState::default();

				Run(async {
					State
						.Insert(
							1,
							json!({ "state": "running", "taskId": "one" }),
						)
						.await;

					State
						.Insert(
							2,
							json!({ "state": "running", "taskId": "two" }),
						)
						.await;

					State.Remove(1).await;

					assert_eq!(State.Get(1), None);

					assert_eq!(
						State.Get(2),
						Some(json!({ "state": "running", "taskId": "two" }))
					);

					// Removing an unknown run id is a no-op.
					State.Remove(404).await;

					assert_eq!(
						State.Get(2),
						Some(json!({ "state": "running", "taskId": "two" }))
					);
				});
			},
		));

		// Oracle: shared/tasks.ts:138-151 (`ITaskDTO` carries `name`,
		// `definition`, `problemMatchers`, `detail` and friends) and
		// mainThreadTask.ts:605-619 (`$resolveTask` converts the extension
		// host's resolved task DTO and returns undefined when the provider
		// resolves nothing). A resolved task DTO is stored under its run id;
		// resolving again replaces it, and an unknown run id has none.
		Checks.push(Verify(
			"resolved-task-definition-is-stored-per-run-id",
			Definitions,
			Family,
			|| {
				let State = TasksState::default();

				Run(async {
					let Fetched = json!({
						"definition": { "script": "build" },
						"name": "build",
						"problemMatchers": ["$tsc"],
						"type": "npm"
					});

					State.StoreTask(4, Fetched.clone()).await;

					assert_eq!(State.GetTask(4), Some(Fetched.clone()));

					assert_eq!(State.GetTask(5), None);

					let Resolved = json!({
						"definition": { "script": "build" },
						"detail": "resolved",
						"name": "build",
						"problemMatchers": ["$tsc"],
						"type": "npm"
					});

					State.StoreTask(4, Resolved.clone()).await;

					assert_eq!(State.GetTask(4), Some(Resolved));

					assert_eq!(State.GetTask(5), None);
				});
			},
		));

		// Oracle: mainThreadTask.ts:571-580 (`$createTaskId(taskDTO)` resolves
		// the task's `_id` built from the keyed task identifier) and
		// tasks.ts:1397-1400 (`createTaskIdentifier` derives a keyed identifier
		// from the task definition), with extHostTask.test.ts:79-91 showing
		// that custom task ids are awaited before a task is returned.
		// Remembering a signature resolves the same minted run id on a later
		// lookup, while a different signature keeps its own id.
		Checks.push(Verify(
			"task-signature-resolves-minted-id",
			Signatures,
			Family,
			|| {
				let State = TasksState::default();

				Run(async {
					assert_eq!(State.TaskIDForSignature("missing"), None);

					State
						.RememberTaskSignature("npm: build".to_string(), 10)
						.await;

					State
						.RememberTaskSignature("npm: test".to_string(), 11)
						.await;

					assert_eq!(
						State.TaskIDForSignature("npm: build"),
						Some(10)
					);

					assert_eq!(State.TaskIDForSignature("npm: test"), Some(11));

					assert_eq!(State.TaskIDForSignature("missing"), None);

					// Re-minting the same signature records the new run id and
					// leaves the other signature untouched.
					State
						.RememberTaskSignature("npm: build".to_string(), 12)
						.await;

					assert_eq!(
						State.TaskIDForSignature("npm: build"),
						Some(12)
					);

					assert_eq!(State.TaskIDForSignature("npm: test"), Some(11));
				});
			},
		));

		Suite::new("VSCode::Tasks", Family, Checks)
	}

	#[cfg(not(feature = "ReactorTasks"))]
	{
		Suite::new(
			"VSCode::Tasks",
			Family,
			vec![Check::Unsupported(
				"VSCode::Tasks::Executions/feature-off",
				"VSCode::Tasks::Executions",
				Family,
				"ReactorTasks not compiled: no task-execution reactor is available to exercise",
			)],
		)
	}
}
