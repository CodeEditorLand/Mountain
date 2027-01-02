//! # Build::Discover: one walk of the Mountain script tree, shared by both transpile lanes
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<Tree, Box<dyn Error>>`: walk `Root` once, collecting
//!   every `.ts`/`.cts` file with its path relative to `Root`, sorted by
//!   forward-slash relative path; `Tree.Root` keeps the watched root.
//! - `Watch(&Tree)`: emit ONE `cargo:rerun-if-changed` for the tree `Root`
//!   directory, the minimal trigger covering every script in the tree.
//! - `MUST` be the one discovery both the default `Walk` lane and the opt-in
//!   `ReactorBuild` lane use (mechanism: one `Fn`).
//! - `MUST` watch the root directory once and emit no per-subdirectory or
//!   per-file triggers: Cargo treats a watched directory as a recursive watch,
//!   so a newly added, removed or modified `.ts`/`.cts` anywhere under `Root`
//!   reruns the build script instead of leaving a stale or missing `OUT_DIR`
//!   module for `Script!`. Emitting any `rerun-if-changed` disables Cargo's
//!   default whole-package watch, so `Build.rs` lists its other required roots
//!   and files explicitly.
//! - `MUST NOT` read or transpile file contents; the lanes own that.
//!
//! ## Limits
//!
//! - Walks the whole tree; there is no skip list. Every `.ts`/`.cts` under
//!   `Configuration/Source` is a script module.
//! - Emits one watch line only; the caller decides when to transpile.

/// One walked script file: absolute path and its path relative to the root.
pub(super) struct Found {
	pub(super) Path: PathBuf,

	pub(super) Relative: PathBuf,
}

/// The discovered script tree: the watched root and every script file.
pub(super) struct Tree {
	pub(super) Root: PathBuf,

	pub(super) Files: Vec<Found>,
}

/// Walk `Root` once: collect every `.ts`/`.cts` file.
pub(super) fn Fn(Root: &Path) -> Result<Tree, Box<dyn std::error::Error>> {
	let mut Paths = Vec::new();

	Walk(Root, &mut Paths)?;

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

	Ok(Tree { Root: Root.to_path_buf(), Files })
}

/// Emit one `cargo:rerun-if-changed` for the script-tree root directory.
pub(super) fn Watch(Tree: &Tree) {
	println!("cargo:rerun-if-changed={}", Tree.Root.display());
}

/// Forward-slash relative path used as the deterministic sort key.
fn Rel_Key(Relative: &Path) -> String {
	Relative
		.components()
		.map(|Each| Each.as_os_str().to_string_lossy().into_owned())
		.collect::<Vec<_>>()
		.join("/")
}

/// Collect `.ts`/`.cts` files under `Dir`, descending into subdirectories.
fn Walk(Dir: &Path, Paths: &mut Vec<PathBuf>) -> std::io::Result<()> {
	for Each in std::fs::read_dir(Dir)? {
		let Each = Each?;

		let Path = Each.path();

		if Path.is_dir() {
			Walk(&Path, Paths)?;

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
