//! # LibraryMountain::RPC::Generated::Gate::Scanning::Rust_Files: collect Rust source files

use std::path::Path;

/// Recursively collects every `*.rs` file under `Dir` into `Out`.
pub(super) fn Fn(Dir:&Path, Out:&mut Vec<std::path::PathBuf>) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			self::Fn(&Path, Out);
		} else if Path.extension().and_then(|Ext| Ext.to_str()) == Some("rs") {
			Out.push(Path);
		}
	}
}
