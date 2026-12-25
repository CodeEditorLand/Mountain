//! # LibraryMountain::TileSet::Query: generic layer queries
//!
//! ## Contract
//!
//! - `Contains::Fn<Set>(Surface)`, `Find::Fn<Set>(Surface)` and
//!   `Each::Fn<Set>(Visit)`: generic membership, lookup and iteration over any
//!   `TileSet::Trait::Trait`.
//!
//! ## Limits
//!
//! - `find` is a linear scan; the generated tables are sorted, the manual table
//!   is sorted, but no binary search is attempted.
//! - No caching: each call rescans the layer.
//! - Nothing at this level: declaration file; the children own each query.

pub mod Contains;

pub mod Each;

pub mod Find;
