//! # LibraryMountain::RunTime::Shutdown::ShutdownCocoonWithRetry::RestartSettleMilliseconds: settle wait
//!
//! ## Contract
//!
//! - `Const`: wait that covers the health monitor's 1 s restart backoff after
//!   an observed exit so a racing respawn is reaped before shutdown continues.
//!
//! ## Limits
//!
//! - Static wait only.

/// Wait that covers the health monitor's 1 s restart backoff after an observed
/// exit so a racing respawn is reaped before shutdown continues.
pub(super) const Const: u64 = 1_250;
