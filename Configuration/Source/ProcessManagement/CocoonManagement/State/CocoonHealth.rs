//! # LibraryMountain::ProcessManagement::CocoonManagement::State::CocoonHealth: shared health state
//!
//! ## Contract
//!
//! - `Const`: shared Cocoon health monitor state behind a standard mutex. The
//!   supervisor event sink is synchronous, so the launch reset and the
//!   crash/check-error issue writers lock briefly and recover a poisoned guard.
//!
//! ## Limits
//!
//! - Lazily initialized once; shared by the launch and supervisor event sink
//!   modules.

/// Shared Cocoon health monitor state behind a standard mutex.
pub(crate) static Const: Lazy<Mutex<HealthMonitor>> =
	Lazy::new(|| Mutex::new(HealthMonitor::new()));

use std::sync::Mutex;

use once_cell::sync::Lazy;

use crate::IPC::Common::HealthStatus::HealthMonitor::HealthStatusHealthMonitor as HealthMonitor;
