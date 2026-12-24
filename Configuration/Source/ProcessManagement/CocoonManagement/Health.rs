//! # LibraryMountain::ProcessManagement::CocoonManagement::Health: Cocoon health monitoring
//!
//! ## Contract
//!
//! - Declares `MonitorCocoonHealthTask` (its `Fn` loop and `CheckOnce`).
//! - `MUST` keep the monitor at its declared module path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns the monitor.

/// Cocoon health monitor loop and single check.
pub mod MonitorCocoonHealthTask;
