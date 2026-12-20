//! # Mountain::Test::Discard: the silent-null gate over Mountain source
//!
//! ## Contract
//!
//! - `Source_Has_No_Silent_Null`: walks every `*.rs` under
//!   `Configuration/Source` and asserts `Store::Discard::Scan_Source` reports
//!   `Silent == 0` for each file; fails naming the files and counts when any
//!   raw `Ok(Value::Null)` / `Ok(json!(null))` remains.
//! - `Typed_Acks_Are_Present`: asserts the tree carries at least one
//!   `Discard::Ack` call (`Typed > 0`), so the gate cannot pass by deletion
//!   alone.
//!
//! ## Limits
//!
//! - Counts syntactic forms only; `Discard::Ack` reason text is not proven
//!   semantically true.
//! - Does not scan `Configuration/Generated` (Water-owned), `Configuration/Build.rs`
//!   or `Test/`.
//!
//! Because: `.notes/plan/Splash-Water/Mission-Mountain-Conversion.md` requires
//! `Scan_Source(...).Silent == 0` over Mountain source.

use std::path::{Path, PathBuf};

use Store::Discard;

/// Root of Mountain's hand-authored source tree.
fn SourceRoot() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("Configuration")
		.join("Source")
}

/// Collects every `*.rs` file under `Dir` into `Out`.
fn Files(Dir:&Path, Out:&mut Vec<PathBuf>) {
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

/// Scans Mountain's source tree for raw null returns and typed acks.
fn Scan_Tree() -> (usize, usize, Vec<(String, usize)>) {
	let Root = SourceRoot();

	let mut Paths = Vec::new();

	Files(&Root, &mut Paths);

	Paths.sort();

	assert!(
		!Paths.is_empty(),
		"no Rust source under {}",
		Root.display()
	);

	let mut Silent = 0usize;

	let mut Typed = 0usize;

	let mut SilentFiles:Vec<(String, usize)> = Vec::new();

	for Path in Paths.iter() {
		let Text = std::fs::read_to_string(Path).expect("read source");

		let Scan = Discard::Scan_Source(&Text)
			.unwrap_or_else(|Error| panic!("scan {}: {Error}", Path.display()));

		Silent += Scan.Silent;

		Typed += Scan.Typed;

		if Scan.Silent > 0 {
			let Relative = Path
				.strip_prefix(&Root)
				.unwrap_or(Path)
				.display()
				.to_string();

			SilentFiles.push((Relative, Scan.Silent));
		}
	}

	(Silent, Typed, SilentFiles)
}

/// Asserts no raw `Ok(Value::Null)` / `Ok(json!(null))` remains.
#[test]
fn Source_Has_No_Silent_Null() {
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

/// Asserts the typed acknowledgement form is actually used.
#[test]
fn Typed_Acks_Are_Present() {
	let (_Silent, Typed, _SilentFiles) = Scan_Tree();

	assert!(
		Typed > 0,
		"expected at least one Discard::Ack call in Mountain source"
	);
}
