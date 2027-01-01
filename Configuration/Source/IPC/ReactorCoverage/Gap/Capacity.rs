//! # LibraryMountain::IPC::ReactorCoverage::Gap::Capacity: gap ring bound
//!
//! ## Contract
//!
//! - `Const` MUST be the fixed maximum number of distinct gap methods retained
//!   by `Gap::Ring::Fn()` (128).
//!
//! ## Limits
//!
//! - Fixed at compile time; the ring never grows beyond this bound.

/// Maximum distinct gap methods retained by the process-wide gap ring.
pub const Const: usize = 128;
