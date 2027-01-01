//! # LibraryMountain::RPC::ReactorRPC::Capacity: bounded registry sizes
//!
//! ## Contract
//!
//! - `GAP` MUST be the fixed maximum number of distinct gap methods retained by
//!   the shared `Reactor::Coverage::GapRing` (128).
//! - `LEDGER` MUST be the fixed maximum number of distinct surfaces retained by
//!   each direction's `Reactor::Routing::Ledger` (256).
//!
//! ## Limits
//!
//! - Fixed at compile time; the registries never grow beyond these bounds.

/// Maximum distinct gap methods retained by the shared gap ring.
pub const GAP: usize = 128;

/// Maximum distinct surfaces retained by each direction's observation ledger.
pub const LEDGER: usize = 256;
