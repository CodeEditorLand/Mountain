//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::Shared::Version::Platform_Asset::Fn: Platform_Asset

/// The first asset whose lowercased name contains a token for this machine's
/// OS and architecture: `(name, url)`, or `None` when the release ships
/// nothing for it.
///
/// The returned name is lowercased; matching is a substring test.
pub fn Fn(Assets:&[Value]) -> Option<(String, String)> {
	let OS = match Hosted::Platform::Os::Const {
		"macos" => ["macos", "darwin", "osx", "apple"],

		"windows" => ["windows", "win", "msi", "exe"],

		_ => ["linux", "deb", "appimage", "rpm"],
	};

	let Arch:&[&str] = match Hosted::Platform::Arch::Const {
		"aarch64" => &["aarch64", "arm64"],

		"x86_64" => &["x86_64", "x64", "amd64"],

		Other => &[Other, Other],
	};

	let Lower = |Text:&str| Text.to_ascii_lowercase();

	Assets
		.iter()
		.filter_map(|Each| {
			let Name = Each.get("name")?.as_str()?;

			let URL = Each.get("url")?.as_str()?;

			let Name = Lower(Name);

			let OSMatch = OS.iter().any(|Token| Name.contains(Token));

			let ArchMatch = Arch.iter().any(|Token| Name.contains(Token));

			match OSMatch && ArchMatch {
				true => Some((Name, URL.to_string())),

				false => None,
			}
		})
		.next()
}

use std::{
	cmp::Ordering,
	path::{Path, PathBuf},
};

use serde_json::Value;
use sha2::Digest;
