//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task: task methods
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: returns true for `Task.Fetch`,
//!   `Task.Execute`, `Task.Terminate`, `terminate_task` and the MainThread task
//!   methods `fetchTasks`, `executeTask`, `terminateTask`, `createTaskId`,
//!   `customExecutionComplete`, `getTaskExecution`,
//!   `registerSupportedExecutions` and `registerTaskSystem`.
//! - `HandlesCommand::Fn(&str) -> bool` and `RouteCommand::Fn(&Arc<RunTime>,
//!   &str, &[Value]) -> Option<Result<Value, String>>`: route the native IPC
//!   task commands (`tasks:executeTask`/`tasks.executeTask`,
//!   `tasks:fetchTasks`/`tasks:getTasks`, `tasks:taskExecutions`,
//!   `tasks:getTaskExecution` and the Grove
//!   `tasks.registerTaskProvider`/`tasks.unregisterTaskProvider` notifications)
//!   through the same `Execution::FetchTasks::Fn`/`Execution::ExecuteTask::Fn`/
//!   `Tasks::Trait` paths; an unclaimed wire returns `None` so the caller can
//!   relay it to Cocoon.
//! - `CreateEffect::Fn<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for a matched method and returns `None`
//!   otherwise.
//! - `Task.Fetch` sends the stored provider list (`handle`, `type`) with the
//!   filter to `ExtHostTaskService$fetchTasks` (5000 ms), which Cocoon maps to
//!   `ExtHostTask.$provideTasks(handle, validTypes)` for each provider. Every
//!   returned task gets a stable `_id` (`task-<run-id>`) and is stored in
//!   `ApplicationState.Feature.Tasks.TaskDefinitions`; a provider failure is
//!   returned as an explicit error instead of silently becoming `[]`.
//! - `Task.Execute` sends a non-locally-spawnable task with its run id and the
//!   stored provider list to `ExtHostTaskService$executeTask` (30000 ms), which
//!   emits the ext-host start lifecycle; the execution is recorded as `running`
//!   in `ApplicationState.Feature.Tasks` with its stable task id.
//! - `Task.Terminate`/`terminate_task` sends a non-local execution to
//!   `ExtHostTaskService$terminateTask` (5000 ms), which emits the ext-host end
//!   lifecycle; the execution state becomes `ended`.
//! - The bare MainThread spellings share those arms; `createTaskId` remembers
//!   the canonical task signature and returns a stable `task-<id>` (reusing an
//!   earlier id for the same signature), `getTaskExecution` resolves a task
//!   handle or DTO to `{ id, task }` using the stored definition and signature,
//!   `customExecutionComplete` records the custom execution result, marks the
//!   execution `ended` with its exit code, emits `sky://task/completed` and
//!   sends `$onDidEndTaskProcess`/`$onDidEndTask`,
//!   `registerSupportedExecutions`/`registerTaskSystem` store their flags and
//!   task-system descriptors in `ApplicationState.Feature.MainThread.Services`.
//! - `Task.Execute` MUST run a `shell`/`process` task locally in Mountain when
//!   the payload carries a `command`/`commandLine` (or `execution.command`,
//!   `execution.commandLine` or `execution.process`): spawn it with
//!   `tokio::process::Command`, register its run id and pid in
//!   `ApplicationState.Feature.Tasks`, stream stdout/stderr line-by-line into
//!   an output channel through `Output::Manager::Trait`, notify Cocoon
//!   `$onWillStartTask` / `$onDidStartTask` / `$onDidStartTaskProcess`, and on
//!   exit mark the run `ended` with its exit code and emit
//!   `sky://task/completed` plus `$onDidEndTaskProcess` / `$onDidEndTask`.
//! - A local task whose definition carries a non-empty `problemMatchers` list
//!   reports `hasDefinedMatchers: true` with that list on the start DTO and
//!   sends `$onDidStartTaskProblemMatchers` after `$onDidStartTaskProcess` and
//!   `$onDidEndTaskProblemMatchers` after `$onDidEndTaskProcess`; a task with
//!   no matchers sends neither. Matcher definitions are resolved and stored at
//!   spawn (`ProblemMatchers::ResolveAll`), every stdout/stderr line is scanned
//!   through the streaming engine as it arrives, and `hasErrors` is true when
//!   any emitted problem has severity `Error` or the process exit code is
//!   nonzero. The emitted markers and resolved definitions are exposed in the
//!   execution state entry (`problems`, `resolvedProblemMatchers`) and in
//!   `sky://task/completed` (`hasErrors`, `problems`).
//! - Matcher resolution uses the built-in table plus named matchers/patterns
//!   contributed by scanned extensions (`contributes.problemMatchers` /
//!   `contributes.problemPatterns` in `ApplicationState.Extension.
//!   ScannedExtensions`); contributed names may `base`/reference each other.
//!   Watching matchers track `background.activeOnStart` and consume begin/end
//!   transition lines. Newly emitted problems are also published to diagnostics
//!   state/events (`SetDiagnostics` -> `sky://diagnostics/changed`) while the
//!   task runs, resolving relative captured paths against the task's cwd.
//! - `Task.Execute` MUST fall back to the Cocoon proxy when the payload is not
//!   a locally spawnable task (extension-provided, custom execution or no
//!   command); Cocoon resolves the provider from the payload list or its Relay
//!   capture and refuses a type with no provider. A handle DTO is first
//!   resolved through the stored `TaskDefinitions` entry.
//! - `Task.Terminate`/`terminate_task` MUST kill a locally spawned process by
//!   pid (and answer `{ id, terminated: true }`) and fall back to the Cocoon
//!   proxy for every other execution.
//! - Refuses a method outside that set by returning `None` (mechanism:
//!   `EffectClaims` in `Matches::Fn` and `match` in `CreateEffect::Fn`).
//! - Refuses an extension-host error by logging a warning and returning the
//!   explicit `Err` for `Task.Fetch`/`Task.Execute`/`Task.Terminate`; a
//!   provider exists must never degrade to an empty task list, a silent null or
//!   an empty acknowledgement.
//!
//! ## Limits
//!
//! - Shell tasks join `args` with best-effort quoting; Windows `cmd.exe`
//!   escaping of embedded quotes is not exact.
//! - Does not validate the filter, task or execution payloads.
//! - `Task.Execute` does not emit `sky://task/execute` (the dead channel was
//!   removed with its Sky listener and catalog row): a locally spawned task
//!   must not be started a second time by Sky's workbench task service.
//! - `fetchTasks`, `executeTask`, `getTaskExecution` and `terminateTask` are
//!   vanilla main-thread APIs (`MainThreadTask`), not `ExtHostTask` proxy
//!   methods. Cocoon's reverse bridge maps the legacy
//!   `ExtHostTaskService$fetchTasks`/`$executeTask`/`$getTaskExecution`/
//!   `$terminateTask` names to the ext-host side (`$provideTasks`,
//!   `$resolveTask`, `$onWillStartTask`/`$onDidStartTask`/
//!   `$onDidStartTaskProcess`, `$OnDidEndTask`).
//! - Extension/custom tasks started through the reverse `executeTask` route
//!   pass terminal id `0`; the route does not await their completion, which
//!   arrives later through `customExecutionComplete` or the provider's own end
//!   notification. Its process-started event carries the payload's
//!   `processId`/`pid` or `0` when no OS pid is available.
//! - A task whose type has no registered provider and no local command is
//!   refused with an explicit error; no local shell spawn is attempted.
//! - Problem matcher notifications only report the start/end markers for
//!   matchers declared on the task definition; Mountain's engine runs only for
//!   locally spawned tasks, so no `$onDidStartTaskProblemMatchers` fires for
//!   provider/custom tasks. The engine resolves the built-in named matchers and
//!   inline definitions plus extension-contributed named matchers/patterns from
//!   scanned manifests; unknown/invalid definitions are skipped with a warning.
//!   Background/watching phases are tracked for line consumption and reporting,
//!   but marker cleanup across phases/runs and workspace
//!   (`fileLocation`/`applyTo`) resolution of captured paths are not
//!   implemented; a matcher list where every definition is unresolved behaves
//!   as an empty engine (`hasErrors` stays the exit code).
//!
//! Cohesive mechanism: `Matches::Fn` and `CreateEffect::Fn` form one `Try!`
//! domain arm.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Task method predicate.
#[path = "Task/Matches.rs"]
pub mod Matches;

/// Task effect constructor.
#[path = "Task/CreateEffect.rs"]
pub mod CreateEffect;

/// Native IPC task command router.
#[path = "Task/RouteCommand.rs"]
pub mod RouteCommand;

/// Task wire and handle helpers.
#[path = "Task/Commands.rs"]
pub mod Commands;

/// Task definition parsing helpers.
#[path = "Task/Definition.rs"]
pub mod Definition;

/// Task registry and signature helpers.
#[path = "Task/Registry.rs"]
pub mod Registry;

/// Task execution lifecycle helpers.
#[path = "Task/Execution.rs"]
pub mod Execution;

/// Task problem-matcher engine and built-in definitions.
#[path = "Task/ProblemMatchers.rs"]
pub mod ProblemMatchers;
