//! # LibraryMountain::Test::Depth::Support::Read_Tree: read a source file or module tree

/// Reads `Relative.rs` when present plus every `.rs` file under the `Relative`
/// module directory.
pub fn Fn(Relative: &str) -> String {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(Relative);

	let mut Out = String::new();

	let File = Root.with_extension("rs");

	if File.is_file() {
		if let Ok(Text) = std::fs::read_to_string(&File) {
			Out.push_str(&Text);

			Out.push('\n');
		}
	}

	if Root.is_dir() {
		let mut Stack = vec![Root];

		while let Some(Dir) = Stack.pop() {
			let Ok(Entries) = std::fs::read_dir(&Dir) else {
				continue;
			};

			for Entry in Entries.flatten() {
				let Path = Entry.path();

				if Path.is_dir() {
					Stack.push(Path);
				} else if Path.extension().is_some_and(|Ext| Ext == "rs") {
					if let Ok(Text) = std::fs::read_to_string(&Path) {
						Out.push_str(&Text);

						Out.push('\n');
					}
				}
			}
		}
	}

	Out
}

use std::path::PathBuf;
