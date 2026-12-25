//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Commands: task wire and handle helpers
//!
//! ## Contract
//!
//! - `HandlesCommand::Fn(&str) -> bool`: returns whether a `tasks:*`/`tasks.*`
//!   wire is routed natively by `RouteCommand::Fn`.
//! - `TaskEventID::Fn(u64) -> String`: formats the stable `task-<n>` id used in
//!   task lifecycle events.
//! - `ParseTaskID::Fn(&str) -> Option<u64>`: parses a numeric or `task-<n>`
//!   task id.
//! - `ExecutionID::Fn(&Value) -> Option<u64>`: reads a run id from a number,
//!   numeric/`task-<n>` string or id-bearing object.
//! - `ProviderHandleOf::Fn(&Value) -> Option<u32>`: reads an extHost
//!   task-provider handle from a number, numeric string or `{ handle }`
//!   wrapper.
//! - `GetTaskExecution::Fn(&RunTime, Value) -> Option<Value>`: resolves a task
//!   handle or DTO to `{ id, task }`, storing the definition.
//!
//! ## Limits
//!
//! - These leaves hold no state; the task registry and wire routing live in
//!   `Registry` and `RouteCommand`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// IPC task command predicate.
#[path = "Commands/HandlesCommand.rs"]
pub mod HandlesCommand;

/// Stable task lifecycle event id.
#[path = "Commands/TaskEventID.rs"]
pub mod TaskEventID;

/// Task id parser.
#[path = "Commands/ParseTaskID.rs"]
pub mod ParseTaskID;

/// Task run id reader.
#[path = "Commands/ExecutionID.rs"]
pub mod ExecutionID;

/// Task provider handle reader.
#[path = "Commands/ProviderHandleOf.rs"]
pub mod ProviderHandleOf;

/// Task execution resolver.
#[path = "Commands/GetTaskExecution.rs"]
pub mod GetTaskExecution;
