//! # LibraryMountain::ProcessManagement::ServerManagement::Health::HealthTimeoutSeconds: health timeout
//!
//! ## Contract
//!
//! - `Const`: timeout for the server health check in seconds.
//!
//! ## Limits
//!
//! - Seconds; converted to a `Duration` by `Fn`.

/// Timeout for the server health check in seconds.
pub(in super::super) const Const:u64 = 60;
