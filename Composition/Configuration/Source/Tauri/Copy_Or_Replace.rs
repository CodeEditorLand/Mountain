//! # MountainComposition::Tauri::Copy_Or_Replace: Copies `Source` to `Dest` as real files; never creates a symlink.

/// Copies `Source` to `Dest` as real files; never creates a symlink.
///
/// A symlink into another Element's `Target` is not a bundle: it dangles as
/// soon as that tree is cleaned, and a `.app` that leaves the repo cannot
/// resolve it. The copy is incremental - a file whose destination already has
/// the same size and mtime is left alone - so a rebuild does not rewrite an
/// unchanged tree or give it fresh mtimes. A stale destination of the other
/// kind (a file where the source is a directory, or a directory where the
/// source is a file) is replaced; stale files inside a directory are pruned by
/// the caller's expected-destination check.
///
/// Directory levels keep their kind-safe replacement here; every leaf file is
/// delegated to the shared `Asset_Plan::Copy_File` (incremental skip,
/// explicit source-mtime preservation, sibling-temporary + rename), so the
/// recursive helper, the synchronous materializer and the opt-in
/// `Asset_Proactor` share one per-file copy semantics.
pub(crate) fn Fn(
	Source:&std::path::Path,

	Dest:&std::path::Path,
) -> std::io::Result<()> {
	let Metadata = std::fs::symlink_metadata(Source)?;

	if Metadata.is_dir() {
		return Copy_Directory(Source, Dest, Dest);
	}

	// A single file destination: the tree root for stale-parent replacement is
	// the destination's parent (created when missing).
	let Root = Dest
		.parent()
		.filter(|Each| !Each.as_os_str().is_empty())
		.unwrap_or_else(|| std::path::Path::new("."));

	super::Asset_Plan::Copy_File(Source, Dest, Root).map(|_| ())
}

/// Replace one stale directory level, then recurse; leaf files go through
/// `Asset_Plan::Copy_File` under the original destination root.
fn Copy_Directory(
	Source:&std::path::Path,

	Dest:&std::path::Path,

	Root:&std::path::Path,
) -> std::io::Result<()> {
	// A stale symlink at the destination is removed first: `create_dir_all`
	// and `copy` would otherwise follow it and write through to its target.
	if let Ok(Existing) = std::fs::symlink_metadata(Dest) {
		if Existing.file_type().is_symlink() {
			std::fs::remove_file(Dest)?;
		}
	}

	// A stale file at the destination cannot become a directory through
	// `create_dir_all`; remove it so the directory tree can replace it.
	if let Ok(Existing) = std::fs::symlink_metadata(Dest) {
		if !Existing.is_dir() {
			std::fs::remove_file(Dest)?;
		}
	}

	std::fs::create_dir_all(Dest)?;

	for Entry in std::fs::read_dir(Source)? {
		let Entry = Entry?;

		let Path = Entry.path();

		let Child = Dest.join(Entry.file_name());

		if std::fs::symlink_metadata(&Path)?.is_dir() {
			Copy_Directory(&Path, &Child, Root)?;
		} else {
			super::Asset_Plan::Copy_File(&Path, &Child, Root)?;
		}
	}

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::Fn as Copy_Or_Replace;

	#[test]
	fn copy_replaces_a_stale_kind_and_skips_an_unchanged_file() {
		let Sandbox = std::env::temp_dir()
			.join(format!("land-copy-or-replace-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Sandbox);

		let Source = Sandbox.join("source");

		let Dest = Sandbox.join("dest");

		std::fs::create_dir_all(Source.join("dir")).expect("source dir");

		std::fs::write(Source.join("dir/a.txt"), "one").expect("a");

		std::fs::write(Source.join("dir/b.txt"), "two").expect("b");

		// A stale file where the source is a directory is replaced, not merged.
		std::fs::write(&Dest, "stale").expect("stale file");

		Copy_Or_Replace(&Source, &Dest).expect("dir over file");

		assert_eq!(
			std::fs::read_to_string(Dest.join("dir/a.txt")).expect("a copied"),
			"one"
		);

		// Force equal mtimes so the incremental size+mtime gate is exercised
		// on every platform, not only where `fs::copy` preserves timestamps.
		let SrcMeta =
			std::fs::metadata(Source.join("dir/a.txt")).expect("src meta");

		let DstFile = std::fs::OpenOptions::new()
			.write(true)
			.open(Dest.join("dir/a.txt"))
			.expect("dest open");

		DstFile
			.set_modified(SrcMeta.modified().expect("src mtime"))
			.expect("set mtime");

		drop(DstFile);

		let Before = std::fs::metadata(Dest.join("dir/a.txt"))
			.expect("dest meta")
			.modified()
			.expect("dest mtime");

		Copy_Or_Replace(&Source, &Dest).expect("unchanged copy");

		let After = std::fs::metadata(Dest.join("dir/a.txt"))
			.expect("dest meta")
			.modified()
			.expect("dest mtime");

		assert_eq!(Before, After, "unchanged file keeps its mtime");

		// A stale directory where the source is a file is replaced.
		let FileSource = Sandbox.join("file.txt");

		std::fs::write(&FileSource, "file").expect("file source");

		let DirDest = Sandbox.join("dir-dest");

		std::fs::create_dir_all(&DirDest).expect("stale dir");

		std::fs::write(DirDest.join("stale.txt"), "stale")
			.expect("stale child");

		Copy_Or_Replace(&FileSource, &DirDest).expect("file over dir");

		assert_eq!(
			std::fs::read_to_string(&DirDest).expect("file copied"),
			"file"
		);

		let _ = std::fs::remove_dir_all(&Sandbox);
	}
}

use std::{
	fs::read_to_string,
	path::{Path, PathBuf},
};

use serde::Serialize;
use serde_json::Value;
use Compositional::Build::Build::BuildBuild as Build;

use self::Fn as Copy_Or_Replace;
use crate::{
	Pipeline::{
		Emit_Route_Features::Fn as Emit_Route_Features,
		Generated::Fn as Generated,
		Out::Fn as Out,
		Require_Fact::Fn as Require_Fact,
		Run::Fn as Run,
		SourceGeneratedRoot::Const as SourceGeneratedRoot,
	},
	Tauri::{
		Configure_Tauri::Fn as Configure_Tauri,
		Ensure_Extensions_Manifest::Fn as Ensure_Extensions_Manifest,
		Materialize_Static_Application_At::Fn as Materialize_Static_Application_At,
		Prepare_Frontend::Fn as Prepare_Frontend,
	},
};
