//! # LibraryMountain::RunTime::Shutdown: graceful service shutdown
//!
//! ## Contract
//!
//! - Schema index: declares `DisposeTerminalsSafely`, `FlushPendingOperations`,
//!   `SaveApplicationState`, `Shutdown`, `ShutdownCocoonWithRetry` and
//!   `ShutdownWithRecovery`; holds no definition of its own.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each shutdown
//!   step.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Disposes active terminals, collecting per-terminal errors.
pub mod DisposeTerminalsSafely;

/// Replies to pending UI requests with a shutdown error.
pub mod FlushPendingOperations;

/// Persists the global memento before teardown.
pub mod SaveApplicationState;

/// Emits the shutdown event and runs `ShutdownWithRecovery`.
pub mod Shutdown;

/// Sends `$shutdown` to Cocoon with retries, then hard-kills the child.
pub mod ShutdownCocoonWithRetry;

/// Runs every shutdown step, collecting errors into one summary.
pub mod ShutdownWithRecovery;
