//! # LibraryMountain::RunTime::Shutdown::ShutdownCocoonWithRetry::GracefulExitBudgetMilliseconds: exit budget
//!
//! ## Contract
//!
//! - `Const`: ext-host deactivation budget (5 s) plus the Cocoon flush gate
//!   (1.5 s) and a spawn/poll margin.
//!
//! ## Limits
//!
//! - Exit observation is polled directly through
//!   `Lifecycle::PollCocoonExit::Fn`, so the health-monitor tick is not part of
//!   this budget.

/// Ext-host deactivation budget (5 s) plus the Cocoon flush gate (1.5 s) and a
/// spawn/poll margin. Exit observation is polled directly through
/// `Lifecycle::PollCocoonExit::Fn`, so the health-monitor tick is not part of
/// this budget.
pub(super) const Const: u64 = 8_000;
