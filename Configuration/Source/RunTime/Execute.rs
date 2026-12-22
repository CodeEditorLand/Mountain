//! # LibraryMountain::RunTime::Execute: effect-to-scheduler bridge
//!
//! ## Contract
//!
//! - Schema index: declares `Run`, `RunWithRetry` and `RunWithTimeout`; holds
//!   no definition of its own.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own execution.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Direct effect execution (trait method).
pub mod Run;

/// Retry-capable effect execution.
pub mod RunWithRetry;

/// Timeout-bounded effect execution.
pub mod RunWithTimeout;
