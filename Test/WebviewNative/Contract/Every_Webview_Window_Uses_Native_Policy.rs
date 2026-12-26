//! # LibraryMountain::Test::WebviewNative::Contract::Every_Webview_Window_Uses_Native_Policy: all window builders are hardened
//!
//! ## Contract
//!
//! - Walks `Configuration/Source/**/*.rs`, selects every file whose executable
//!   text contains `WebviewWindowBuilder::new`, and asserts each such file also
//!   contains `WebviewNative::Configure::Fn(` and `WebviewNative::Harden::Fn(`.
//! - Asserts at least the three known sites (main window, auxiliary window,
//!   extension webview panel) are found, so a renamed builder cannot make the
//!   gate vacuously pass.
//! - `MUST` fail when a new webview window is added without the native shell
//!   policy or an existing one drops it (mechanism: `assert!`).

#[test]
fn Fn() {

	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Source = Root.join("Configuration/Source");

	let mut Files = Vec::new();

	Collect(&Source, &mut Files);

	let mut Sites = Vec::new();

	for File in Files {
		let Text = std::fs::read_to_string(&File).expect("read Rust source");

		let Code = Code_Only(&Text);

		if Code.contains("WebviewWindowBuilder::new") {
			Sites.push((File, Code));
		}
	}

	assert!(
		Sites.len() >= 3,

		"expected at least the main, auxiliary and webview-panel builders; \
		 found {} site(s)",
		Sites.len()
	);

	for (File, Code) in Sites {
		let Name = File.display().to_string();

		assert!(
			Code.contains("WebviewNative::Configure::Fn("),

			"{Name} creates a webview window without WebviewNative::Configure::Fn"
		);

		assert!(
			Code.contains("WebviewNative::Harden::Fn("),

			"{Name} creates a webview window without WebviewNative::Harden::Fn"
		);
	}
}

/// Appends every `.rs` file under `Directory` to `Files`.
fn Collect(Directory:&std::path::Path, Files:&mut Vec<std::path::PathBuf>) {

	for Entry in std::fs::read_dir(Directory).expect("read source directory") {
		let Entry = Entry.expect("read source entry");

		let Path = Entry.path();

		if Path.is_dir() {
			Collect(&Path, Files);
		} else if Path.extension().and_then(|Ext| Ext.to_str()) == Some("rs") {
			Files.push(Path);
		}
	}
}

use crate::Support::Code_Only;
