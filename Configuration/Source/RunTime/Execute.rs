//! # Mountain::RunTime::Execute: effect-to-scheduler bridge
//!
//! ## What this is
//!
//! Bridge between the declarative `Action::Struct` system and the Echo
//! work-stealing scheduler: bare `Run` (trait method), `RunWithTimeout` and
//! `RunWithRetry`; it declares all three children and holds no definition of
//! its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own
//!   execution.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Direct effect execution (trait method).
pub mod Run;

/// Retry-capable effect execution.
pub mod RunWithRetry;

/// Timeout-bounded effect execution.
pub mod RunWithTimeout;
