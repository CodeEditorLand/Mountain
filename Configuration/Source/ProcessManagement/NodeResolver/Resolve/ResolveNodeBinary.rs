//! # LibraryMountain::ProcessManagement::NodeResolver::Resolve::ResolveNodeBinary: cached Node resolution
//!
//! ## Contract
//!
//! - `Fn::Fn(<ApplicationHandle>) -> ResolvedNode::Struct`: returns the cached
//!   resolution, otherwise runs `ResolveUncached::Fn`, queries the version,
//!   logs path/source/version, runs `CheckMinMajor`, and caches the result.
//! - `MUST` store the first resolution in `Resolved::Const` for the process
//!   lifetime.
//! - Refuses nothing locally: an unresolved chain falls back to bare `node`
//!   with `NodeSource::Path` from `ResolveUncached::Fn`.
//!
//! ## Limits
//!
//! - Does not revalidate a cached path if the binary later disappears.
//! - Does not fail when the binary is missing or its version is unknown; it
//!   logs `version=unknown`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Fn;

pub mod Resolved;
