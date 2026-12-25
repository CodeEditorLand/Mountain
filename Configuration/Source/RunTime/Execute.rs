//! # LibraryMountain::RunTime::Execute: effect execution bridge
//!
//! ## Contract
//!
//! - Schema index: declares `Run`, `RunWithRetry`, `RunWithTimeout` and (behind
//!   `ReactorLanes`) `ReactorLanes`; holds no definition of its own.
//! - `ReactorLanes` owns the bounded admission semaphores and direct Tokio
//!   spawn used by `Run` when the feature is enabled; with the feature off the
//!   existing Echo-backed paths stay compiled unchanged.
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

/// Opt-in bounded execution lanes for awaiting effect and IPC work.
#[cfg(feature = "ReactorLanes")]
pub mod ReactorLanes;
