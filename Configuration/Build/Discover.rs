//! # Build::Discover: one walk of the Mountain script tree, shared by both transpile lanes
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<Tree, Box<dyn Error>>`: walk `Root` once, collecting
//!   every visited directory (root included) and every `.ts`/`.cts` file with
//!   its path relative to `Root`, sorted by forward-slash relative path.
//! - `Watch(&Tree)`: emit `cargo:rerun-if-changed` for every visited directory
//!   and then for every discovered script.
//! - `MUST` be the one discovery both the default `Walk` lane and the opt-in
//!   `ReactorBuild` lane use (mechanism: one `Fn`).
//! - `MUST` watch directories as well as files: per-file triggers alone cannot
//!   see a newly added or removed `.ts`/`.cts` script, so Cargo would not rerun
//!   the build script and `OUT_DIR` would keep a stale or missing module for
//!   `Script!`.
//! - `MUST NOT` read or transpile file contents; the lanes own that.
//!
//! ## Limits
//!
//! - Walks the whole tree; there is no skip list. Every `.ts`/`.cts` under
//!   `Configuration/Source` is a script module.
//! - Emits watch lines only; the caller decides when to transpile.

/// One walked script file: absolute path and its path relative to the root.
pub(super) struct Found {

	pub(super) Path: PathBuf,

	pub(super) Relative: PathBuf,
}

/// The discovered script tree: every visited directory and every script file.
pub(super) struct Tree {

	pub(super) Directories: Vec<PathBuf>,

	pub(super) Files: Vec<Found>,
}

/// Walk `Root` once: collect every directory and every `.ts`/`.cts` file.
pub(super) fn Fn(Root: &Path) -> Result<Tree, Box<dyn std::error::Error>> {

	let mut Directories = Vec::new();

	let mut Paths = Vec::new();

	Walk(Root, &mut Directories, &mut Paths)?;

	let mut Files: Vec<Found> = Paths
		.into_iter()
		.map(|Path| {
			let Relative = Path
				.strip_prefix(Root)
				.map(Path::to_path_buf)
				.unwrap_or_default();

			Found { Path, Relative }
		})
		.collect();

	Files.sort_by(|Left, Right| {
		Rel_Key(&Left.Relative).cmp(&Rel_Key(&Right.Relative))
	});

	Ok(Tree { Directories, Files })
}

/// Emit `cargo:rerun-if-changed` for every walked directory and every script.
pub(super) fn Watch(Tree: &Tree) {

	for Directory in &Tree.Directories {
		println!("cargo:rerun-if-changed={}", Directory.display());
	}

	for Each in &Tree.Files {
		println!("cargo:rerun-if-changed={}", Each.Path.display());
	}
}

/// Forward-slash relative path used as the deterministic sort key.
fn Rel_Key(Relative: &Path) -> String {

	Relative
		.components()
		.map(|Each| Each.as_os_str().to_string_lossy().into_owned())
		.collect::<Vec<_>>()
		.join("/")
}

/// Collect directories and `.ts`/`.cts` files under `Dir`, descending into
/// subdirectories.
fn Walk(
	Dir: &Path,

	Directories: &mut Vec<PathBuf>,

	Paths: &mut Vec<PathBuf>,
) -> std::io::Result<()> {

	Directories.push(Dir.to_path_buf());

	for Each in std::fs::read_dir(Dir)? {
		let Each = Each?;

		let Path = Each.path();

		if Path.is_dir() {
			Walk(&Path, Directories, Paths)?;

			continue;
		}

		let Extension = Path.extension().and_then(|Each| Each.to_str());

		if Extension == Some("ts") || Extension == Some("cts") {
			Paths.push(Path);
		}
	}

	Ok(())
}

use std::path::{Path, PathBuf};
