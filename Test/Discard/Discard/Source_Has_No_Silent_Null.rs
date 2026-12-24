//! # LibraryMountain::Test::Discard::Discard::Source_Has_No_Silent_Null: Source_Has_No_Silent_Null

use std::path::{Path, PathBuf};

use Store::Foundation::Discard;
use crate::Support::Files::Fn as Files;
use crate::Support::Scan_Tree::Fn as Scan_Tree;
use crate::Support::SourceRoot::Fn as SourceRoot;

/// Asserts no raw `Ok(Value::Null)` / `Ok(json!(null))` remains.
#[test]
fn Fn() {
	let (Silent, Typed, SilentFiles) = Scan_Tree();

	assert!(
		Silent == 0,
		"silent null returns {} across {} file(s) (typed acks {}): {:?}",
		Silent,
		SilentFiles.len(),
		Typed,
		SilentFiles
	);
}
