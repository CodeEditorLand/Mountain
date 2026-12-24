//! # LibraryMountain::Test::Discard::Support::Files: shared test helper

use std::path::{Path, PathBuf};

use Store::Foundation::Discard;
use crate::Support::Scan_Tree::Fn as Scan_Tree;
use crate::Support::SourceRoot::Fn as SourceRoot;

/// Collects every `*.rs` file under `Dir` into `Out`.
pub fn Fn(Dir:&Path, Out:&mut Vec<PathBuf>) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			Files(&Path, Out);
		} else if Path.extension().and_then(|Ext| Ext.to_str()) == Some("rs") {
			Out.push(Path);
		}
	}
}
