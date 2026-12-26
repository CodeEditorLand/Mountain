//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Commands::HandlesCommand: IPC task command predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: returns whether `MethodName` is an IPC task command
//!   routed natively by `RouteCommand::Fn` (the remaining `tasks:*` wires stay
//!   on the Cocoon tier).
//!
//! ## Limits
//!
//! - Does not route or execute the command; `RouteCommand::Fn` owns routing.

/// Returns whether `MethodName` is an IPC task command routed natively by
/// `RouteCommand::Fn` (the remaining `tasks:*` wires stay on the Cocoon tier).
pub fn Fn(MethodName:&str) -> bool {

	matches!(
		MethodName,

		"tasks:executeTask"
			| "tasks.executeTask"
			| "tasks:fetchTasks"
			| "tasks.fetchTasks"
			| "tasks:getTasks"
			| "tasks.getTasks"
			| "tasks:taskExecutions"
			| "tasks.taskExecutions"
			| "tasks:getTaskExecution"
			| "tasks.getTaskExecution"
			| "tasks.registerTaskProvider"
			| "tasks.unregisterTaskProvider"
			| "tasks.unregisterEvent"
	)
}
