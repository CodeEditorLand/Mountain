//! # LibraryMountain::ProcessManagement::NodeResolver::Resolve::ResolveNodeBinary: cached Node resolution
//!
//! ## Contract
//!
//! - `Fn::Fn(<ApplicationHandle>) -> ResolvedNode::ContractResolvedNode`:
//!   returns the cached resolution while `CachedIsUsable::Fn` holds (the binary
//!   still exists, or the resolution is the bare `node` PATH fallback),
//!   otherwise runs `ResolveUncached::Fn` again, queries the version, logs
//!   path/source/version, runs `CheckMinMajor`, and caches the first result in
//!   `Resolved::Const`.
//! - `MUST` store the first resolution in `Resolved::Const` for the process
//!   lifetime and never return a cached filesystem path whose binary has
//!   disappeared (mechanism: `CachedIsUsable::Fn` before the cache hit).
//! - Refuses nothing locally: an unresolved chain falls back to bare `node`
//!   with `NodeSource::Path` from `ResolveUncached::Fn`.
//!
//! ## Limits
//!
//! - Does not overwrite the first cache entry: after a vanished cached binary
//!   is re-resolved, later calls re-resolve again instead of returning the
//!   stale path.
//! - Does not fail when the binary is missing or its version is unknown; it
//!   logs `version=unknown`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Fn;

pub mod CachedIsUsable;

pub mod Resolved;
