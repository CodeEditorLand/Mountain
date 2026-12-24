//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Execution: task execution lifecycle helpers
//!
//! ## Contract
//!
//! - `FetchTasks::Fn(&Arc<RunTime>, Value) -> Result<Vec<Value>, String>`:
//!   fetches tasks from every registered provider through Cocoon and stores a
//!   stable `task-<id>` for each returned task.
//! - `ExecuteTask::Fn(&Arc<RunTime>, Value) -> Result<Value, String>`:
//!   resolves and executes one task: local shell/process tasks spawn directly,
//!   provider/custom tasks go through Cocoon's reverse `executeTask`.
//! - `TerminateTask::Fn(&Arc<RunTime>, Value) -> Result<Value, String>`:
//!   terminates a task: local pid tasks are killed directly, every other
//!   execution is forwarded to Cocoon's reverse `terminateTask`.
//! - `SpawnLocalTask::Fn(&RunTime, TaskSpec::Struct) -> Result<Value, String>`:
//!   spawns a task locally, streams its output and wires lifecycle events.
//! - `KillProcess::Fn(u32)`: kills a Mountain-spawned process by pid,
//!   best-effort.
//! - `RunningTasks::Static` and `RunningTaskMap::Fn`: the process-wide map of
//!   live Mountain-spawned task processes (run id → OS pid).
//!
//! ## Limits
//!
//! - Does not match methods or construct effects; `Matches::Fn` and
//!   `CreateEffect::Fn` own those.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Task fetch flow.
pub mod FetchTasks;

/// Task execution flow.
pub mod ExecuteTask;

/// Task termination flow.
pub mod TerminateTask;

/// Local task process spawner.
pub mod SpawnLocalTask;

/// Local process killer.
pub mod KillProcess;

/// Live spawned-task map storage.
pub mod RunningTasks;

/// Live spawned-task map accessor.
pub mod RunningTaskMap;
