//! # LibraryMountain::ProcessManagement::CocoonManagement::Contract::HealthCheckIntervalSeconds: health poll interval
//!
//! ## Contract
//!
//! - `Const: u64`: interval in seconds between Cocoon health checks.
//!
//! ## Limits
//!
//! - Seconds.

/// Interval in seconds between Cocoon health checks.
pub(in super::super::super) const Const:u64 = 5;
