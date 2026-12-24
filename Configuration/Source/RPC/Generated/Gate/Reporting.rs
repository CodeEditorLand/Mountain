//! # LibraryMountain::RPC::Generated::Gate::Reporting: gate report and hard check
//!
//! ## Contract
//!
//! - Declares the gate reporting children: `Report` and `Check`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own reporting and
//!   refusal.

/// Builds the route-gate summary from the compiled generated artifacts.
pub mod Report;

/// Hard route gate: returns the exact counts when green, refuses otherwise.
pub mod Check;
