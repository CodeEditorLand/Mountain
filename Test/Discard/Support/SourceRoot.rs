//! # LibraryMountain::Test::Discard::Support::SourceRoot: shared test helper

use std::path::{Path, PathBuf};

use Store::Foundation::Discard;
use crate::Support::Files::Fn as Files;
use crate::Support::Scan_Tree::Fn as Scan_Tree;

/// Root of Mountain's hand-authored source tree.
pub fn Fn() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("Configuration")
		.join("Source")
}
