//! # LibraryMountain::RPC::Generated::Gate::Contract: gate inputs and report types
//!
//! ## Contract
//!
//! - Declares the gate contract children: `ExpectedDispatch`, `ExpectedGaps`,
//!   `Summary`, `Lookup` and `Input`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the constants,
//!   report type, resolution port and input tables.

/// Expected dispatch row count.
pub mod ExpectedDispatch;

/// Expected explicit gap shapes.
pub mod ExpectedGaps;

/// Route-gate report counts and failing rows.
pub mod Summary;

/// Resolution port over a generated table set.
pub mod Lookup;

/// Input tables for `Evaluate`.
pub mod Input;
