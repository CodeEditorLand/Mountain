//! # LibraryMountain::RPC::Generated::Gate::Verification: gate evaluation
//!
//! ## Contract
//!
//! - Declares the gate evaluation children: `Evaluate` (the pure evaluator) and
//!   the private `Generated_Lookup` production lookup backed by the compiled
//!   generated tables.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own evaluation.

/// Pure route-gate evaluator.
pub mod Evaluate;

/// Production lookup backed by the compiled generated tables.
pub(super) mod Generated_Lookup;
