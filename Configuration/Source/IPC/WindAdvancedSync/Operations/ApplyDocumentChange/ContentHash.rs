//! # LibraryMountain::IPC::WindAdvancedSync::Operations::ApplyDocumentChange::ContentHash: computes a stable hex hash for the synchronized content

/// Computes a stable hex hash for the synchronized content.
pub(in crate::IPC::WindAdvancedSync::Operations::Document::ApplyDocumentChange) fn Fn(
	Content: &str,
) -> String {
	let mut Hasher = DefaultHasher::new();

	Content.hash(&mut Hasher);

	format!("{:016x}", Hasher.finish())
}

use std::{
	collections::hash_map::DefaultHasher,
	hash::{Hash, Hasher},
};
