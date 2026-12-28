//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::Shared::Version::Platform_Asset::Fn: Platform_Asset

/// The first installer asset whose name contains a token for this machine's
/// OS and architecture: `(name, url)`, or `None` when the release ships
/// nothing for it.
///
/// Matching is a case-insensitive substring test, but the returned name keeps
/// the feed's original casing: `DownloadUpdate` looks the asset's declared
/// `size` and its `<name>.sha256` sidecar up by exact name, so a lowercased
/// name would silently bypass both checks. Checksum and signature sidecars
/// (`*.sha256`, `*.sig`, `*.asc`) are metadata, never installers, and are
/// skipped even when they contain the OS and architecture tokens.
pub fn Fn(Assets:&[Value]) -> Option<(String, String)> {

	let OS = match Hosted::Platform::OS::Const {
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
			let Original = Each.get("name")?.as_str()?;

			let URL = Each.get("url")?.as_str()?;

			let Name = Lower(Original);

			if Name.ends_with(".sha256")

				|| Name.ends_with(".sig")

				|| Name.ends_with(".asc")

			{
				return None;
			}

			let OSMatch = OS.iter().any(|Token| Name.contains(Token));

			let ArchMatch = Arch.iter().any(|Token| Name.contains(Token));

			match OSMatch && ArchMatch {
				true => Some((Original.to_string(), URL.to_string())),

				false => None,
			}
		})
		.next()
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	/// Matching is case-insensitive, but the feed's original asset name is
	/// returned so the declared size and the `.sha256` sidecar can be found.
	#[test]
	fn selected_asset_keeps_original_name() {
		let Name =
			"Land_1.2.3_Windows_Linux_macOS_x64_x86_64_amd64_arm64_aarch64.exe";

		let Assets = vec![json!({
			"name": Name,
			"size": 4096,
			"url": "https://example.invalid/installer",
		})];

		let (Found, URL) = super::Fn(&Assets).expect("a matching asset");

		assert_eq!(Found, Name);

		assert_eq!(URL, "https://example.invalid/installer");
	}

	/// A checksum sidecar listed before the installer is never selected as the
	/// installer.
	#[test]
	fn checksum_sidecar_is_not_an_installer() {
		let Sidecar = json!({
			"name": "Land_1.2.3_windows_x64-setup.exe.sha256",
			"size": 64,
			"url": "https://example.invalid/sidecar",
		});

		let Installer = json!({
			"name": "Land_1.2.3_windows_x64-setup.exe",
			"size": 4096,
			"url": "https://example.invalid/installer",
		});

		let (Found, URL) =
			super::Fn(&[Sidecar, Installer]).expect("the installer asset");

		assert_eq!(Found, "Land_1.2.3_windows_x64-setup.exe");

		assert_eq!(URL, "https://example.invalid/installer");
	}

	#[test]
	fn no_matching_asset_is_none() {
		let Assets = vec![
			json!({ "name": "notes.txt", "url": "https://example.invalid" }),
		];

		assert!(super::Fn(&Assets).is_none());
	}
}

use std::{
	cmp::Ordering,
	path::{Path, PathBuf},
};

use serde_json::Value;
