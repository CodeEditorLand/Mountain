//! # LibraryMountain::ProcessManagement::CocoonManagement::Contract::MaxRestartAttempts: restart ceiling
//!
//! ## Contract
//!
//! - `Const: u32`: restart-attempt ceiling for the supervisor's crash-loop
//!   budget.
//!
//! ## Limits
//!
//! - Read by the supervisor's declarative restart policy; a deliberate reload
//!   bypasses an exhausted budget once.

/// Restart-attempt ceiling for the supervisor's crash-loop budget.
pub(crate) const Const: u32 = 5;
