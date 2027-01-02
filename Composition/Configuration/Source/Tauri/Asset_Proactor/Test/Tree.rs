//! # MountainComposition::Tauri::Asset_Proactor::Test::Tree: snapshot one tree as sorted (relative slash path, bytes) rows

/// Snapshot one tree as sorted `(relative slash path, bytes)` rows.
pub(super) fn Fn(Root: &Path) -> Vec<(String, Vec<u8>)> {
	let mut Out: Vec<(String, Vec<u8>)> = Vec::new();

	let mut Stack: Vec<PathBuf> = vec![Root.to_path_buf()];

	while let Some(Dir) = Stack.pop() {
		let Ok(Entries) = std::fs::read_dir(&Dir) else {
			continue;
		};

		for Entry in Entries.flatten() {
			let Path = Entry.path();

			let Ok(Meta) = std::fs::symlink_metadata(&Path) else {
				continue;
			};

			if Meta.is_dir() {
				Stack.push(Path);
			} else {
				let Relative = Path
					.strip_prefix(Root)
					.expect("relative")
					.to_string_lossy()
					.replace('\\', "/");

				Out.push((
					Relative,
					std::fs::read(&Path).expect("read tree file"),
				));
			}
		}
	}

	Out.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	Out
}

use std::path::{Path, PathBuf};
