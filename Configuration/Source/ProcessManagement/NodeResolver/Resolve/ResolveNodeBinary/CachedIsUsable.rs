//! # LibraryMountain::ProcessManagement::NodeResolver::Resolve::ResolveNodeBinary::CachedIsUsable: cache entry validity
//!
//! ## Contract
//!
//! - `Fn(&ResolvedNode::Struct) -> bool`: whether a cached resolution can still
//!   be used. A filesystem probe result is usable while its binary exists; the
//!   bare `node` PATH fallback is always usable because the OS resolves it at
//!   spawn time.
//! - Refuses a vanished filesystem candidate with `false` (mechanism:
//!   `Path::exists`).
//!
//! ## Limits
//!
//! - Checks existence only, not that the binary is executable or runs.

/// Whether a cached Node resolution can still be used.
pub(super) fn Fn(Cached:&ResolvedNode::Struct) -> bool {
	if Cached.Source == NodeSource::Enum::Path {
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
		let Missing = ResolvedNode::Struct {
			Path:PathBuf::from(
				"mountain-node-binary-that-does-not-exist-9f3a7c",
			),

			Source:NodeSource::Enum::Nvm,
		};

		assert!(!Fn(&Missing));

		let Fallback = ResolvedNode::Struct {
			Path:PathBuf::from("node"),

			Source:NodeSource::Enum::Path,
		};

		assert!(Fn(&Fallback));
	}

	/// Asserts an existing filesystem candidate is usable.
	#[test]
	fn ExistingCandidateIsUsable() {
		let Existing = std::env::current_exe().expect("current exe");

		let Candidate = ResolvedNode::Struct {
			Path:Existing,

			Source:NodeSource::Enum::Shipped,
		};

		assert!(Fn(&Candidate));
	}
}
