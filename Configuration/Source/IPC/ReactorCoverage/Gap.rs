//! # LibraryMountain::IPC::ReactorCoverage::Gap: bounded process-wide gap registry
//!
//! ## Contract
//!
//! - `Capacity::Const` MUST be the fixed maximum number of distinct gap methods
//!   retained by the process-wide ring (128).
//! - `Ring::Fn()` MUST return the same `&'static Reactor::Coverage::GapRing` on
//!   every call, initialized with `Capacity::Const`.
//!
//! ## Limits
//!
//! - The ring is in-process, non-durable and bounded; evicted methods lose
//!   their per-method count while cumulative totals stay available.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Capacity;

pub mod Ring;
