//! # LibraryMountain::ProcessManagement::NodeResolver::Resolve::ResolveNodeBinary::CachedIsUsable: cache entry validity
//!
//! ## Contract
//!
//! - `Fn(&ResolvedNode::ContractResolvedNode) -> bool`: whether a cached
//!   resolution can still be used. A filesystem probe result is usable while
//!   its binary exists; the bare `node` PATH fallback is always usable because
//!   the OS resolves it at spawn time.
//! - Refuses a vanished filesystem candidate with `false` (mechanism:
//!   `Path::exists`).
//!
//! ## Limits
//!
//! - Checks existence only, not that the binary is executable or runs.

/// Whether a cached Node resolution can still be used.
pub(super) fn Fn(Cached: &ResolvedNode::ContractResolvedNode) -> bool {
	if Cached.Source == NodeSource::ContractNodeSource::Path {
		return true;
	}

	Cached.Path.exists()
}

use crate::ProcessManagement::NodeResolver::Contract::{
	NodeSource,
	ResolvedNode,
};

/// Proves the cache validity predicate distinguishes vanished candidates from
/// the PATH fallback and existing files.
#[cfg(test)]
mod Tests {
	use std::path::PathBuf;

	use super::Fn;
	use crate::ProcessManagement::NodeResolver::Contract::{
		NodeSource,
		ResolvedNode,
	};

	/// Asserts a missing probe path is unusable while the bare PATH fallback
	/// remains usable.
	#[test]
	fn MissingFilesystemCandidateIsNotUsableButPathFallbackIs() {
		assert!(!Fn(&ResolvedNode::ContractResolvedNode {
			Path: PathBuf::from(
				"mountain-node-binary-that-does-not-exist-9f3a7c",
			),

			Source: NodeSource::ContractNodeSource::Nvm,
		}));

		assert!(Fn(&ResolvedNode::ContractResolvedNode {
			Path: PathBuf::from("node"),

			Source: NodeSource::ContractNodeSource::Path,
		}));
	}

	/// Asserts an existing filesystem candidate is usable.
	#[test]
	fn ExistingCandidateIsUsable() {
		assert!(Fn(&ResolvedNode::ContractResolvedNode {
			Path: std::env::current_exe().expect("current exe"),

			Source: NodeSource::ContractNodeSource::Shipped,
		}));
	}
}
