//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::Shared::Cache::Is_Cached::Fn: Is_Cached

/// Whether `Path` is inside the update cache, so `ApplyUpdate` and
/// `QuitAndInstall` never open an arbitrary file.
///
/// Both paths go through `Hosted::File::Reads::Canonical::Resolve` so `..` segments,
/// symlinks and Windows verbatim prefixes cannot escape the cache; a lexical
/// prefix check is the fallback when the cache or target does not exist yet.
pub fn Fn(Path: &Path) -> bool {
	let Directory = super::Cache_Directory::Fn();

	match (
		Hosted::File::Reads::Canonical::Resolve(Path),
		Hosted::File::Reads::Canonical::Resolve(&Directory),
	) {
		(Ok(Resolved), Ok(Root)) => Resolved.starts_with(Root),

		_ => Path.starts_with(Directory),
	}
}

use std::{
	cmp::Ordering,
	path::{Path, PathBuf},
};

use serde_json::Value;
