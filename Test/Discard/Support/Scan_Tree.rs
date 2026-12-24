//! # LibraryMountain::Test::Discard::Support::Scan_Tree: shared test helper

use std::path::{Path, PathBuf};

use Store::Foundation::Discard;
use crate::Support::Files::Fn as Files;
use crate::Support::SourceRoot::Fn as SourceRoot;

/// Scans Mountain's source tree for raw null returns and typed acks.
pub fn Fn() -> (usize, usize, Vec<(String, usize)>) {
	let Root = SourceRoot();

	let mut Paths = Vec::new();

	Files(&Root, &mut Paths);

	Paths.sort();

	assert!(!Paths.is_empty(), "no Rust source under {}", Root.display());

	let mut Silent = 0usize;

	let mut Typed = 0usize;

	let mut SilentFiles:Vec<(String, usize)> = Vec::new();

	for Path in Paths.iter() {
		let Text = std::fs::read_to_string(Path).expect("read source");

		let Scan = Discard::Scan_Source::Fn(&Text)
			.unwrap_or_else(|Error| panic!("scan {}: {Error}", Path.display()));

		Silent += Scan.Silent;

		Typed += Scan.Typed;

		if Scan.Silent > 0 {
			SilentFiles.push((
				Path.strip_prefix(&Root).unwrap_or(Path).display().to_string(),
				Scan.Silent,
			));
		}
	}

	(Silent, Typed, SilentFiles)
}
