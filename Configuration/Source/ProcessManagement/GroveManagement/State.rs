//! # LibraryMountain::ProcessManagement::GroveManagement::State: Grove health state
//!
//! ## Contract
//!
//! - `GroveHealth::Const`: shared health monitor state behind a standard mutex, used by the
//!   launch event sink and the shared health tick for exact `[GroveHealth]` score/issue logs.
//! - PID and last exit are read from the shared `"grove"` supervisor snapshot; no Grove PID/exit
//!   mirror cells remain.
//!
//! ## Limits
//!
//! - In-memory only; shared with the launch sink.

/// Shared Grove health monitor state.
pub mod GroveHealth {
	use std::sync::Mutex;

	use once_cell::sync::Lazy;

	use crate::IPC::Common::HealthStatus::HealthMonitor::HealthStatusHealthMonitor as HealthMonitor;

	/// Shared Grove health monitor state behind a standard mutex.
	pub(crate) static Const: Lazy<Mutex<HealthMonitor>> =
		Lazy::new(|| Mutex::new(HealthMonitor::new()));
}
