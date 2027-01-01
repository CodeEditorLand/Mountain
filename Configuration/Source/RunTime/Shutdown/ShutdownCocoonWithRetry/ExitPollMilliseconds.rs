//! # LibraryMountain::RunTime::Shutdown::ShutdownCocoonWithRetry::ExitPollMilliseconds: poll interval
//!
//! ## Contract
//!
//! - `Const`: interval between exit-observation polls.
//!
//! ## Limits
//!
//! - Static interval only.

/// Interval between exit-observation polls.
pub(super) const Const: u64 = 100;
