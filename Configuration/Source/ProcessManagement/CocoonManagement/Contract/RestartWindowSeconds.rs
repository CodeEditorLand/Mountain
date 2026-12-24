//! # LibraryMountain::ProcessManagement::CocoonManagement::Contract::RestartWindowSeconds: restart budget window
//!
//! ## Contract
//!
//! - `Const: u64`: quiet window after which the health monitor resets its
//!   restart budget.
//!
//! ## Limits
//!
//! - Seconds.

/// Quiet window after which the health monitor resets its restart budget.
pub(in super::super::super) const Const:u64 = 300;
