//! # LibraryMountain::ProcessManagement::CocoonManagement::Health: Cocoon health monitoring
//!
//! ## Contract
//!
//! - Declares `MonitorCocoonHealthTask` (its `Fn` healthy-tick loop); exit
//!   observation, crash recording and restart scheduling are owned by the
//!   shared process supervisor and the launch event sink.
//! - `MUST` keep the monitor at its declared module path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns the monitor.

/// Cocoon health monitor loop.
pub mod MonitorCocoonHealthTask;
