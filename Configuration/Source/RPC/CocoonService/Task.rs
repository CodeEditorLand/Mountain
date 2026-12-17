//! # Mountain::RPC::CocoonService::Task: task handlers
//!
//! ## What this is
//!
//! Task-domain handlers for `CocoonService`: `ExecuteTask::Fn`,
//! `RegisterTaskProvider::Fn` and `TerminateTask::Fn`; it declares all three
//! children and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own task
//!   execution.
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// ExecuteTask handler: executes a registered task.
pub mod ExecuteTask;

/// RegisterTaskProvider handler: registers a task provider with the
/// environment.
pub mod RegisterTaskProvider;

/// TerminateTask handler: terminates a running task.
pub mod TerminateTask;
