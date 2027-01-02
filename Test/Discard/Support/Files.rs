//! # LibraryMountain::Test::Discard::Support::Files: shared test helper

/// Collects every `*.rs` file under `Dir` into `Out`.
pub fn Fn(Dir: &Path, Out: &mut Vec<PathBuf>) {
	Out.extend(TestSupport::SourceTree::Walk::Fn(Dir, &["rs"], &[]));
}

use std::path::{Path, PathBuf};

use Store::Foundation::Discard;

use crate::Support::{
	Scan_Tree::Fn as Scan_Tree,
	SourceRoot::Fn as SourceRoot,
};
