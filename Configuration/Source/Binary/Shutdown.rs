//! # LibraryMountain::Binary::Shutdown: graceful shutdown sequences
//!
//! ## Contract
//!
//! - Declares the shutdown children called from the `RunEvent::ExitRequested`
//!   handler in `Binary::Main::Entry`: `Exit`, `RuntimeShutdown` and
//!   `SchedulerShutdown`.
//! - `MUST NOT` re-export child items: callers use the full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own shutdown.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Logs the terminal id and exits the process through the exit funnel.
pub mod Exit;

/// Stops the `ApplicationRunTime` and its services.
pub mod RuntimeShutdown;

/// Stops the Echo scheduler after taking exclusive ownership of it.
pub mod SchedulerShutdown;
