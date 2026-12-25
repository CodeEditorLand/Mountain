//! # LibraryMountain::Environment::Runtime::TasksProvider: `Tasks::Trait` over task state
//!
//! ## Contract
//!
//! - Implements `Common::Tasks::Trait` for `MountainEnvironment` over
//!   `ApplicationState.Feature.Tasks` (`TaskProviders`, `TaskDefinitions`,
//!   `ActiveExecutions`, `TaskSignatures`).
//! - `RegisterTaskProvider(TaskType, ProviderHandle, SideCarIdentifier)` stores
//!   the extHost provider handle and task type in `TaskProviders`.
//! - `UnregisterTaskProvider(TaskType)` removes the handle registered for that
//!   type; an absent type is logged and acknowledged (idempotent).
//! - `FetchTasks(TaskType)` calls the shared `Task::Execution::FetchTasks::Fn`
//!   flow (Cocoon reverse `ExtHostTaskService$fetchTasks` →
//!   `ExtHostTask.$provideTasks`), assigns stable `task-<id>` ids and stores
//!   `TaskDefinitions`.
//! - `ExecuteTask(Task)` calls the shared `Task::Execution::ExecuteTask::Fn`
//!   flow: local shell/process spawn when a command exists, otherwise reverse
//!   `executeTask` with the provider list and run id; records `state: running`.
//! - `TerminateTask(TaskExecutionID)` calls the shared
//!   `Task::Execution::TerminateTask::Fn` flow: local pid kill first, otherwise
//!   reverse `terminateTask`; marks the execution `ended`.
//! - `GetTaskExecution(TaskExecutionID)` returns the stored execution as a
//!   `Tasks::DTO::Execution::TaskExecution::Struct` (id, task, pid, exitCode,
//!   isCompleted) or `Ok(None)` when the id is unknown/malformed.
//! - `GetTaskExecutions()` returns every non-ended execution as a
//!   `Tasks::DTO::Execution::TaskExecution::Struct` value.
//! - `OnDidStartTask`, `OnDidEndTask`, `OnDidStartTaskProcess` and
//!   `OnDidEndTaskProcess` subscribe the listener handle through
//!   `SubscriptionProvider` on `tasks.onDidStartTask`, `tasks.onDidEndTask`,
//!   `tasks.onDidStartTaskProcess` and `tasks.onDidEndTaskProcess`.
//! - Refuses a missing managed `ApplicationRunTime` or a reverse failure with
//!   `Error_Common::Enum::IPCError` (mechanism: `map_err` on the shared flow).
//!
//! ## Limits
//!
//! - `FetchTasks`/`ExecuteTask`/`TerminateTask` delegate to the Track task
//!   flow, so they inherit its reverse-call timeouts and its extension/custom
//!   task lifecycle limits (no awaited completion, terminalId 0).
//! - `GetTaskExecutions` filters `state == "ended"`. Ended entries remain in
//!   `ActiveExecutions` only for bounded retention: `Finish` evicts the oldest
//!   ended executions beyond `MaxRetainedExecutions` (256) together with their
//!   task definitions, while active executions are never evicted.
//! - `UnregisterTaskProvider` cannot remove a provider whose handle was not
//!   registered for that type; it logs and returns `Ok(())`.
//! - `SideCarIdentifier` is accepted by `RegisterTaskProvider` but only logged:
//!   `TaskExecutionState.TaskProviders` stores `{ handle, type }`, and the
//!   shared Track task flow
//!   (`Track/Effect/CreateEffectForRequest/Task/Execution/`) addresses
//!   `cocoon-main` for `executeTask`/`terminateTask` and the task callbacks.
//!   Cross-sidecar task routing needs the sidecar stored per provider and the
//!   shared flow to read it (recorded limit; this provider cannot route a task
//!   without changing that shared state and flow).
//! - Sky event emission stays in the shared Track task flow
//!   (`sky://task/completed` on end); this provider does not emit
//!   `sky://task/execute` or `sky://task/terminate` requests. Those two dead
//!   channels were removed from the `SkyEvent` table, the Sky listeners and the
//!   generated `SkyChannels.ts` catalog: their only emitters were the legacy
//!   typed gRPC handlers `RPC/CocoonService/Task/ExecuteTask.rs` and
//!   `RPC/CocoonService/Task/TerminateTask.rs`, which are unreachable because
//!   `Vine.proto`'s `CocoonService` exposes only the four generic RPCs and
//!   whose `//! ## Legacy` header excludes them from provenance. Task starts
//!   and stops travel through the shared Track task flow and the generic JSON
//!   IPC envelope, not through a typed RPC.
//! - The `OnDid*` overrides record listener handles in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only and delivers
//!   nothing; task lifecycle events are emitted out-of-band by the shared Track
//!   task flow and generic Cocoon task notifications.

pub mod Contract;

pub mod Dto;

pub mod Methods;
