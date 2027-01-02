//! # LibraryMountain::ProcessManagement::GroveManagement: Grove WASM extension host lifecycle
//!
//! ## Contract
//!
//! - Declares `Contract`, `State`, `Lifecycle` and `Launch`.
//! - `State::GroveHealth::Const` owns the health monitor cell for exact `[GroveHealth]` logs;
//!   PID and last exit are read from the shared `"grove"` supervisor snapshot.
//! - `Lifecycle::InitializeGrove::Fn` is the GroveStart entry; `Lifecycle::HardKillGrove::Fn`
//!   stops the `"grove"` child through the shared Sidecar helper and releases the shared session scope.
//! - Respawn is owned by `Hosted::Platform::Process::Supervisor` through `ChildSpecification::With_Respawn`.
//!
//! ## Limits
//!
//! - Does not own a duplicate restart handler, health monitor, PID/exit mirror or sweep implementation.
//! - `MaxRestartAttempts` (5) and `RestartWindowSeconds` (300) are declarative supervisor policy.

/// Port constants, handshake/backoff timings and the bundle probe.
pub mod Contract;

/// Grove health state (single GroveHealth leaf).
pub mod State;

/// Launch and hard-kill lifecycle operations.
pub mod Lifecycle;

/// Grove process launch, log classification and stale sweep.
pub mod Launch;
