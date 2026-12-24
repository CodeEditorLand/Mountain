//! # LibraryMountain::ProcessManagement::CocoonManagement::Contract::MaxRestartAttempts: restart ceiling
//!
//! ## Contract
//!
//! - `Const: u32`: restart-attempt ceiling for the health monitor's crash-loop
//!   budget.
//!
//! ## Limits
//!
//! - Read by the health monitor; a deliberate reload bypasses an exhausted
//!   budget once.

/// Restart-attempt ceiling for the health monitor's crash-loop budget.
pub(in super::super::super) const Const:u32 = 5;
