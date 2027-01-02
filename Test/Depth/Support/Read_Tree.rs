//! # LibraryMountain::Test::Depth::Support::Read_Tree: read a source file or module tree

/// Reads `Relative` or `Relative.rs` when present plus every `.rs`, `.ts` and
/// `.tsx` source file under the `Relative` module directory.
pub fn Fn(Relative: &str) -> String {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(Relative);

	let mut Out = String::new();

	let Source = if Root.is_file() {
		Some(Root.clone())
	} else if Root.with_extension("rs").is_file() {
		Some(Root.with_extension("rs"))
	} else {
		None
	};

	if let Some(File) = Source {
		if let Ok(Text) = std::fs::read_to_string(&File) {
			Out.push_str(&Text);

			Out.push('\n');
		}
	}

	let Directory = if Root.is_dir() {
		Some(Root)
	} else if Root.with_extension("").is_dir() {
		Some(Root.with_extension(""))
	} else {
		None
	};

	if let Some(Root) = Directory {
		let mut Stack = vec![Root];

		while let Some(Dir) = Stack.pop() {
			let Ok(Entries) = std::fs::read_dir(&Dir) else {
				continue;
			};

			for Entry in Entries.flatten() {
				let Path = Entry.path();

				if Path.is_dir() {
					Stack.push(Path);
				} else if Path.extension().is_some_and(|Ext| {
					Ext == "rs" || Ext == "ts" || Ext == "tsx"
				}) {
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
