//! # LibraryMountain::ProcessManagement::ServerManagement::Health::HealthIntervalMilliseconds: poll interval
//!
//! ## Contract
//!
//! - `Const`: interval between health polls in milliseconds.
//!
//! ## Limits
//!
//! - Milliseconds.

/// Interval between health polls in milliseconds.
pub(crate) const Const: u64 = 200;
