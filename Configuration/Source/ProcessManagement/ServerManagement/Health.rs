//! # LibraryMountain::ProcessManagement::ServerManagement::Health: server health polling
//!
//! ## Contract
//!
//! - Declares `HealthIntervalMilliseconds`, `HealthTimeoutSeconds` and
//!   `WaitHealthy`.
//! - `MUST` keep each helper at its declared module path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one constant or
//!   poller.

/// Interval between health polls in milliseconds.
pub mod HealthIntervalMilliseconds;

/// Timeout for the server health check in seconds.
pub mod HealthTimeoutSeconds;

/// Polls the server URL until a 2xx/3xx response or the timeout.
pub mod WaitHealthy;
