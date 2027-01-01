//! # LibraryMountain::ProcessManagement::CocoonManagement::Contract::RestartWindowSeconds: restart budget window
//!
//! ## Contract
//!
//! - `Const: u64`: quiet window after which the supervisor's restart policy
//!   resets its restart budget.
//!
//! ## Limits
//!
//! - Seconds.

/// Quiet window after which the supervisor's restart policy resets its restart
/// budget.
pub(crate) const Const: u64 = 300;
