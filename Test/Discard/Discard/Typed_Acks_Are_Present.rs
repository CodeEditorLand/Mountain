//! # LibraryMountain::Test::Discard::Discard::Typed_Acks_Are_Present: Typed_Acks_Are_Present

use std::path::{Path, PathBuf};

use Store::Foundation::Discard;
use crate::Support::Files::Fn as Files;
use crate::Support::Scan_Tree::Fn as Scan_Tree;
use crate::Support::SourceRoot::Fn as SourceRoot;

/// Asserts the typed acknowledgement form is actually used.
#[test]
fn Fn() {
	let (_Silent, Typed, _SilentFiles) = Scan_Tree();

	assert!(
		Typed > 0,
		"expected at least one Discard::Ack::Fn call in Mountain source"
	);
}
