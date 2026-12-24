//! # LibraryMountain::ProcessManagement::CocoonManagement::Health::MonitorCocoonHealthTask: Cocoon health monitor
//!
//! ## Contract
//!
//! - `Fn::Fn(state: Arc<Mutex<CocoonProcessState::Struct>>)`: loops every
//!   `Contract::HealthCheckIntervalSeconds::Const`, calls `CheckOnce::Fn`, and
//!   exits when the child is gone (a respawn starts a fresh monitor, so two
//!   monitors never observe the same child).
//! - `CheckOnce::Fn(&Arc<Mutex<CocoonProcessState::Struct>>, bool) -> bool`:
//!   checks `try_wait`; on exit it records the last exit, clears the
//!   child/running/PID/start-time state, adds a `ProcessCrashed` health issue
//!   and schedules a restart with backoff `1, 2, 4, 8, 16` s up to
//!   `Contract::MaxRestartAttempts::Const` unless `RestartSuppressed` is set
//!   for a deliberate shutdown/close. A one-shot `ForceRestart` (reload)
//!   bypasses an exhausted budget and resets it. The budget also resets after
//!   `Contract::RestartWindowSeconds::Const` without a restart. Returns `true`
//!   while a child is still running and `false` when it exited or was absent.
//! - Refuses a missing child by logging once and returning `false`; check
//!   errors are logged and recorded as `ProcessCheckError` (mechanism:
//!   `match`).
//!
//! ## Limits
//!
//! - Does not restart the process itself; it only sends a backoff duration on
//!   `RestartTx` when present. `Launch::SpawnRestartHandler::Fn` re-checks
//!   `RestartSuppressed` before respawning so a backoff already queued when a
//!   shutdown/close begins is dropped.
//! - Does not verify health beyond `try_wait` (no RPC ping).
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Monitors the Cocoon child until it exits or the handle is absent.
pub mod Fn;

/// Checks the stored child once and schedules restarts on exit.
pub mod CheckOnce;
