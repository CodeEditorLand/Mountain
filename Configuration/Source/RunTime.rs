//! # LibraryMountain::RunTime: effect execution engine
//!
//! ## Contract
//!
//! - Schema index: declares `ApplicationRunTime`, `Execute` and `Shutdown`;
//!   holds no definition of its own.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the runtime
//!   struct, execution and shutdown.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Application runtime struct, `Create`, and its `Has::Trait` and
/// `Environment::Trait` impls.
pub mod ApplicationRunTime;

/// Effect execution wrappers: run, run with retry, run with timeout.
pub mod Execute;

/// Graceful service shutdown and lifecycle management (dispose terminals, flush
/// ops, save state).
pub mod Shutdown;
