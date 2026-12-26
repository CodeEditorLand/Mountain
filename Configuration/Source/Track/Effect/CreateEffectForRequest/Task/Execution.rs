//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Execution: task execution lifecycle helpers
//!
//! ## Contract
//!
//! - `FetchTasks::Fn(&Arc<RunTime>, Value) -> Result<Vec<Value>, String>`:
//!   fetches tasks from every registered provider through Cocoon and stores a
//!   stable `task-<id>` for each returned task.
//! - `ExecuteTask::Fn(&Arc<RunTime>, Value) -> Result<Value, String>`: resolves
//!   and executes one task: local shell/process tasks spawn directly,
//!   provider/custom tasks go through Cocoon's reverse `executeTask`.
//! - `TerminateTask::Fn(&Arc<RunTime>, Value) -> Result<Value, String>`:
//!   terminates a task: local pid tasks are killed directly, every other
//!   execution is forwarded to Cocoon's reverse `terminateTask`.
//! - `SpawnLocalTask::Fn(&RunTime, TaskSpec::Struct) -> Result<Value, String>`:
//!   spawns a task locally, streams its output and wires lifecycle events.
//! - `KillProcess::Fn(u32)`: kills a Mountain-spawned process by pid, returning
//!   `Ok(())` only when the killer command succeeded and an explicit error
//!   otherwise.
//! - `RunningTasks::Static` and `RunningTaskMap::Fn`: the process-wide map of
//!   live Mountain-spawned task processes (run id → OS pid).
//! - `TaskProblemResultsStorage::Static` and `TaskProblemResults::Fn`: the
//!   process-wide map of per-run problem-matcher results (resolved matcher
//!   definitions stored at spawn, final markers and `hasErrors` at end).
//! - `TaskProblemDiagnostics::URIOf`/`Entries`: convert emitted problem markers
//!   into `Diagnostic::Manager::Trait::SetDiagnostics` payloads for streaming
//!   publication to diagnostics state/events.
//!
//! ## Limits
//!
//! - Does not match methods or construct effects; `Matches::Fn` and
//!   `CreateEffect::Fn` own those.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Task fetch flow.
#[path = "Execution/FetchTasks.rs"]
pub mod FetchTasks;

/// Task execution flow.
#[path = "Execution/ExecuteTask.rs"]
pub mod ExecuteTask;

/// Task termination flow.
#[path = "Execution/TerminateTask.rs"]
pub mod TerminateTask;

/// Local task process spawner.
#[path = "Execution/SpawnLocalTask.rs"]
pub mod SpawnLocalTask;

/// Local process killer.
#[path = "Execution/KillProcess.rs"]
pub mod KillProcess;

/// Live spawned-task map storage.
#[path = "Execution/RunningTasks.rs"]
pub mod RunningTasks;

/// Live spawned-task map accessor.
#[path = "Execution/RunningTaskMap.rs"]
pub mod RunningTaskMap;

/// Task problem-matcher results storage.
#[path = "Execution/TaskProblemResultsStorage.rs"]
pub mod TaskProblemResultsStorage;

/// Task problem-matcher results accessor.
#[path = "Execution/TaskProblemResults.rs"]
pub mod TaskProblemResults;

/// Streaming task problem markers to diagnostics payloads.
#[path = "Execution/TaskProblemDiagnostics.rs"]
pub mod TaskProblemDiagnostics;
