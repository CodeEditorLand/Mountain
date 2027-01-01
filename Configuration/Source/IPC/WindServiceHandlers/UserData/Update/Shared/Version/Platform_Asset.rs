//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::Shared::Version::Platform_Asset::Fn: Platform_Asset

/// The first installer asset whose name contains a token for this machine's
/// OS and architecture and whose extension is an installer format for this
/// OS (`exe`/`msi` on Windows, `dmg`/`pkg` on macOS, `deb`/`rpm`/`appimage`
/// on Linux): `(name, url)`, or `None` when the release ships nothing for it.
///
/// Matching is a case-insensitive substring test, but the returned name keeps
/// the feed's original casing: `DownloadUpdate` looks the asset's declared
/// `size` and its `<name>.sha256`/`<name>.asc`/`<name>.sig` sidecars up by
/// exact name, so a lowercased name would silently bypass those checks.
/// Checksum, signature and updater-bundle assets (`.sha256`, `.sig`, `.asc`,
/// `.tar.gz`) never match the installer-extension rule.
pub fn Fn(Assets:&[Value]) -> Option<(String, String)> {

	let (OS, Extensions):(&[&str], &[&str]) = match Hosted::Platform::OS::Const {
		"macos" => (&["macos", "darwin", "osx", "apple"], &["dmg", "pkg"]),

		"windows" => (&["windows", "win", "msi", "exe"], &["exe", "msi"]),

		_ => (
			&["linux", "deb", "appimage", "rpm"],

			&["deb", "rpm", "appimage"],
		),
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

			let Installer = Extensions.iter().any(|Extension| {
				Name.ends_with(&format!(".{Extension}"))
			});

			match Installer
				&& OS.iter().any(|Token| Name.contains(Token))

				&& Arch.iter().any(|Token| Name.contains(Token))

			{
				true => Some((Original.to_string(), URL.to_string())),

				false => None,
			}
		})
		.next()
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	/// An installer asset name that carries every OS and architecture token
	/// and the host's installer extension.
	fn Installer_Name(Stem:&str) -> String {
		let Extension = match Hosted::Platform::OS::Const {
			"macos" => "dmg",

			"windows" => "exe",

			_ => "deb",
		};

		format!("{Stem}.{Extension}")
	}

	/// Matching is case-insensitive, but the feed's original asset name is
	/// returned so the declared size and sidecars can be found.
	#[test]
	fn selected_asset_keeps_original_name() {
		let Name = Installer_Name(
			"Land_1.2.3_Windows_Linux_macOS_x64_x86_64_amd64_arm64_aarch64",
		);

		let Assets = vec![json!({
			"name": Name,
			"size": 4096,
			"url": "https://example.invalid/installer",
		})];

		let (Found, URL) = super::Fn(&Assets).expect("a matching asset");

		assert_eq!(Found, Name);

		assert_eq!(URL, "https://example.invalid/installer");
	}

	/// A checksum, signature or updater-bundle asset listed before the
	/// installer is never selected as the installer.
	#[test]
	fn sidecar_and_bundle_assets_are_not_installers() {
		let Name = Installer_Name(
			"Land_1.2.3_Windows_Linux_macOS_x64_x86_64_amd64_arm64_aarch64",
		);

		let Assets = vec![
			json!({
				"name": format!("{Name}.sha256"),
				"size": 64,
				"url": "https://example.invalid/sha256",
			}),

			json!({
				"name": format!("{Name}.sig"),
				"size": 128,
				"url": "https://example.invalid/sig",
			}),

			json!({
				"name": format!("{Name}.asc"),
				"size": 256,
				"url": "https://example.invalid/asc",
			}),

			json!({
				"name": "Land_1.2.3_windows_x64.app.tar.gz",
				"size": 4096,
				"url": "https://example.invalid/bundle",
			}),

			json!({
				"name": Name,
				"size": 4096,
				"url": "https://example.invalid/installer",
			}),
		];

		let (Found, URL) =
			super::Fn(&Assets).expect("the installer asset");

		assert_eq!(Found, Name);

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
