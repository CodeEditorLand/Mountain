//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SkyEmit::Lifecycle: lifecycle emits
//!
//! ## Contract
//!
//! - Declares the four lifecycle sky-emit handler modules: `DebugLifecycle`,
//!   `TaskCompleted`, `TestsLifecycle` and `TreeRefresh`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each emit.

/// Emits `sky://debug/<suffix>` for `debug.*` notifications.
pub mod DebugLifecycle;

/// Removes a finished task and emits `sky://task/completed`.
pub mod TaskCompleted;

/// Emits `sky://tests/*` for test-run notifications.
pub mod TestsLifecycle;

/// Emits `sky://tree-view/refresh` with the parameters verbatim.
pub mod TreeRefresh;
