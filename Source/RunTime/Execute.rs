//! Bridge between the declarative `Action::Struct` system and the Echo
//! work-stealing scheduler. Three entry points: bare `Run` (trait method),
//! `RunWithTimeout`, and `RunWithRetry`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Direct effect execution (trait method).
pub mod Run;

/// Retry-capable effect execution.
pub mod RunWithRetry;

/// Timeout-bounded effect execution.
pub mod RunWithTimeout;
