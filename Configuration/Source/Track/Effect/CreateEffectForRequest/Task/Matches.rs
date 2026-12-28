//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Matches: task method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: returns true for the task methods claimed by
//!   `EffectClaims::Claims("Task")` (`Task.Fetch`, `Task.Execute`,
//!   `Task.Terminate`, `terminate_task` and the MainThread task methods
//!   `fetchTasks`, `executeTask`, `terminateTask`, `createTaskId`,
//!   `customExecutionComplete`, `getTaskExecution`,
//!   `registerSupportedExecutions` and `registerTaskSystem`).
//!
//! ## Limits
//!
//! - Refuses any other method by returning `false` (mechanism:
//!   `EffectClaims::Claims("Task")`).

/// Returns whether `MethodName` is one of the task methods.
pub fn Fn(MethodName:&str) -> bool {

	crate::EffectClaims::Claims("Task").contains(&MethodName)
}
