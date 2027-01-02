//! # LibraryMountain::ProcessManagement::GroveManagement::Health::MonitorGroveHealthTask: Grove health monitor
//!
//! ## Contract
//!
//! - `Fn::Fn()`: loops every `Contract::HealthCheckIntervalSeconds::Const`,
//!   reads `Hosted::Platform::Process::Supervisor::Runtime::Query::Snapshot::Fn("
//!   grove")` and logs the healthy PID while the phase is `Ready`; exits when
//!   the child is gone (`Stopped`, `Failed`, `Idle` or `Backing_Off`) because a
//!   respawn starts a fresh monitor.
//!
//! ## Limits
//!
//! - Does not restart the process itself and does not detect exits: the
//!   supervisor actor observes the exit and its event sink records it.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

/// Monitors the Grove child until it exits or the handle is absent, logging
/// healthy ticks while it is ready.
pub mod Fn;
