//! # LibraryMountain::ProcessManagement::CocoonManagement::Health::MonitorCocoonHealthTask: Cocoon health monitor
//!
//! ## Contract
//!
//! - `Fn::Fn()`: loops every `Contract::HealthCheckIntervalSeconds::Const`,
//!   reads `Hosted::Platform::Process::Supervisor::Runtime::Query::Snapshot::Fn("
//!   cocoon")` and logs the healthy PID while the phase is `Ready`; exits when
//!   the child is gone (`Stopped`, `Failed`, `Idle` or `Backing_Off`) because a
//!   respawn starts a fresh monitor, so two monitors never observe the same
//!   child.
//! - Crash detection, exit recording, health issues and restart scheduling are
//!   owned by the supervisor actor and its correlated event sink: the actor
//!   observes the child exit directly (no `try_wait` polling lag) and emits
//!   `Exited` / `Restart_Scheduled` / `Restart_Refused` to the launch sink.
//!
//! ## Limits
//!
//! - Does not restart the process itself; the supervisor's restart policy and
//!   `Launch::SpawnRestartHandler` own the backoff and respawn.
//! - Does not verify health beyond supervisor phase (`Ready`), matching the
//!   previous `try_wait`-only check (no RPC ping).
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Monitors the Cocoon child until it exits or the handle is absent.
pub mod Fn;
