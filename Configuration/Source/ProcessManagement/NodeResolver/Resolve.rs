//! # LibraryMountain::ProcessManagement::NodeResolver::Resolve: Node resolution
//!
//! ## Contract
//!
//! - Declares `ResolveNodeBinary` (cached resolution with its `Fn` and
//!   `Resolved` children) and `ResolveUncached` (the probe ladder).
//! - `MUST` keep each resolver at its declared module path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one resolver.

/// Cached Node resolution for the process lifetime.
pub mod ResolveNodeBinary;

/// Uncached first-hit-wins Node probe ladder.
pub mod ResolveUncached;
