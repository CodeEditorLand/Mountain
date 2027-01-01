//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::Shared::Cache::Cached_Installer::Fn: Cached_Installer

/// The cached installer with the highest version parsed from its file name.
///
/// Versioned files win over unversioned ones; equal versions and unversioned
/// files are ordered by modification time (newest first). Returns `None` when
/// the cache directory is unreadable or empty.
pub fn Fn() -> Option<PathBuf> {

	let mut Best:Option<(Option<String>, std::time::SystemTime, PathBuf)> =
		None;

	for Entry in std::fs::read_dir(&super::Cache_Directory::Fn()).ok()? {
		let Ok(Entry) = Entry else { continue };

		let Path = Entry.path();

		if !Path.is_file() {
			continue;
		}

		// A `<name>.sha256`, `<name>.asc` or `<name>.sig` sidecar is
		// verification metadata, never an installer, even when its name
		// carries a version-like run. A `.<name>.<pid>.partial` file is an
		// unfinished `Download_Asset` write, never a downloadable update
		// either.
		if Path
			.extension()
			.and_then(|Extension| Extension.to_str())
			.map(|Extension| {
				Extension.eq_ignore_ascii_case("sha256")

					|| Extension.eq_ignore_ascii_case("asc")

					|| Extension.eq_ignore_ascii_case("sig")

					|| Extension.eq_ignore_ascii_case("partial")
			})
			.unwrap_or(false)

		{
			continue;
		}

		let Ok(Modified) = Entry.metadata().and_then(|Meta| Meta.modified())

		else {
			continue;
		};

		let Version = Path
			.file_name()
			.and_then(|Name| Name.to_str())
			.and_then(super::super::Version::Version_From_Name::Fn);

		let Candidate = (Version, Modified, Path);

		let Wins = match &Best {
			None => true,

			Some(Current) => {
				match (&Candidate.0, &Current.0) {
					(Some(Left), Some(Right)) => {
						match super::super::Version::Compare_Version::Fn(
							Left, Right,
						) {
							Ordering::Greater => true,

							Ordering::Less => false,

							Ordering::Equal => Candidate.1 > Current.1,
						}
					},

					(Some(_), None) => true,

					(None, Some(_)) => false,

					(None, None) => Candidate.1 > Current.1,
				}
			},
		};

		if Wins {
			Best = Some(Candidate);
		}
	}

	Best.map(|(_, _, Path)| Path)
}

use std::{
	cmp::Ordering,
	path::{Path, PathBuf},
};

use serde_json::Value;
