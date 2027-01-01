//! # LibraryMountain::Binary::Host::DebugREPL::Capacity: watcher ring capacity
//!
//! ## Contract
//!
//! - `Const`: how many watcher lines are kept (256).
//!
//! ## Limits
//!
//! - Fixed at compile time.

/// How many watcher lines are kept.
pub(in super::super) const Const: usize = 256;
