//! # Mountain::RunTime: effect execution engine
//!
//! ## What this is
//!
//! The runtime environment driving `Action::Struct` pipelines through the Echo
//! scheduler: `ApplicationRunTime` (struct and lifecycle), `Execute` (direct,
//! retry, timeout wrappers) and `Shutdown` (graceful service shutdown).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own
//!   execution.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Runtime struct definition (accessible as
/// `RunTime::ApplicationRunTime::ApplicationRunTime`).
pub mod ApplicationRunTime;

/// Effect execution wrappers: run, run with retry, run with timeout.
pub mod Execute;

/// Graceful service shutdown and lifecycle management (dispose terminals, flush
/// ops, save state).
pub mod Shutdown;
