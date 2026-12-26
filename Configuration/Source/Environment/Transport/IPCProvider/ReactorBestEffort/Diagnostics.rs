//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort::Diagnostics: metrics access
//!
//! ## Contract
//!
//! - `Snapshot()` MUST return `Global::Shared().metrics()`, an owned
//!   `BestEffortMetrics` copy of counters and retained gaps.
//!
//! ## Limits
//!
//! - Reading the snapshot locks the proactor state briefly; it does not wait
//!   for in-flight deliveries.

use super::{BestEffortMetrics, Global};

/// Take an owned diagnostic snapshot of the shared proactor.
pub fn Snapshot() -> BestEffortMetrics { Global::Shared().metrics() }
