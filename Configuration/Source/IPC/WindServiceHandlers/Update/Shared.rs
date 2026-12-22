//! # LibraryMountain::IPC::WindServiceHandlers::Update::Shared: feed and cache
//!
//! ## Contract
//!
//! - `Current_Version() -> String`: the crate version from `CARGO_PKG_VERSION`.
//! - `Latest_Release() -> Result<Value, String>`: fetches the product's latest
//!   release feed and returns `{ tag, url, publishedAt, assets }` with each
//!   asset `{ name, url, size }`.
//! - `Compare_Version(&str, &str) -> Ordering`: compares dotted version
//!   segments numerically, ignoring a leading `v` and a `-` pre-release suffix;
//!   a segment with no leading digits compares as `0`.
//! - `Platform_Asset(&[Value]) -> Option<(String, String)>`: returns the
//!   lowercased name and URL of the first asset whose name contains a token for
//!   this OS and architecture.
//! - `Cache_Directory() -> PathBuf`: `~/.fcd/cache/updates`.
//! - `Download_Asset(&str, &str) -> Result<PathBuf, String>`: fetches the URL
//!   whole and writes it into the cache, returning the file path.
//! - `Cached_Installer() -> Option<PathBuf>`: the most recently modified file
//!   in the cache.
//! - `Is_Cached(&Path) -> bool`: whether the path starts with the cache
//!   directory.
//! - `Open_Installer() -> Result<(), String>`: opens the newest cached
//!   installer after the cache-containment check; refuses an empty cache, a
//!   path outside the cache or an opener failure.
//! - `MUST` route every update handler through these helpers so they agree on
//!   what "latest" means and where a download lands.
//! - Refuses a feed that is unreachable, non-success or without `tag_name` with
//!   `Err(String)` naming the step (mechanism: `map_err`/`ok_or_else`).
//!
//! ## Limits
//!
//! - `Download_Asset` does not check the HTTP status: whatever body a failed
//!   response carries is written to the cache.
//! - `Platform_Asset` matches by substring and takes the first hit; it does not
//!   verify that the asset is a runnable installer.
//! - `Cached_Installer` orders by file modification time, not release version,
//!   and ignores unreadable entries.

use std::{
	cmp::Ordering,
	path::{Path, PathBuf},
};

use serde_json::Value;

/// The release feed the update check reads.
const Feed:&str =
	"https://api.github.com/repos/CodeEditorLand/Land/releases/latest";

/// The version of this build.
pub fn Current_Version() -> String { env!("CARGO_PKG_VERSION").to_string() }

/// Compares two dotted version strings segment by segment, numerically.
///
/// A leading `v` and a `-` pre-release suffix are ignored; a segment with no
/// leading ASCII digits compares as `0`, and missing segments compare as `0`.
pub fn Compare_Version(Left:&str, Right:&str) -> Ordering {

	let Parse = |Text:&str| -> Vec<u64> {
		Text.trim()
			.trim_start_matches('v')
			.split('-')
			.next()
			.unwrap_or("")
			.split('.')
			.map(|Part| {
				Part.chars()
					.take_while(|Each| Each.is_ascii_digit())
					.collect::<String>()
					.parse::<u64>()
					.unwrap_or(0)
			})
			.collect()
	};

	let LeftParts = Parse(Left);

	let RightParts = Parse(Right);

	let Width = LeftParts.len().max(RightParts.len());

	for Index in 0..Width {
		let L = LeftParts.get(Index).copied().unwrap_or(0);

		let R = RightParts.get(Index).copied().unwrap_or(0);

		match L.cmp(&R) {
			Ordering::Equal => continue,

			Other => {
				return Other;
			},
		}
	}

	Ordering::Equal
}

/// The newest published release: `{ tag, url, publishedAt, assets }`, where
/// each asset is `{ name, url, size }`.
///
/// # Errors
///
/// Returns `Err(String)` when the HTTP client cannot be built, the feed is
/// unreachable, answers a non-success status, or returns a body without
/// `tag_name`.
pub async fn Latest_Release() -> Result<Value, String> {

	let Response = reqwest::Client::builder()
		.user_agent(format!("Land/{}", Current_Version()))
		.build()
		.map_err(|Error| format!("update: client build failed: {Error}"))?
		.get(Feed)
		.send()
		.await
		.map_err(|Error| {
			format!("update: release feed unreachable: {Error}")
		})?;

	if !Response.status().is_success() {
		return Err(format!(
			"update: release feed answered {}",

			Response.status()
		));
	}

	let Body:Value = Response
		.json()
		.await
		.map_err(|Error| format!("update: release body unreadable: {Error}"))?;

	let Tag = Body
		.get("tag_name")
		.and_then(Value::as_str)
		.ok_or_else(|| String::from("update: release body has no tag_name"))?;

	let URL = Body.get("html_url").and_then(Value::as_str).unwrap_or("");

	let Published =
		Body.get("published_at").and_then(Value::as_str).unwrap_or("");

	let Assets:Vec<Value> = Body
		.get("assets")
		.and_then(Value::as_array)
		.map(|List| {
			List.iter()
				.filter_map(|Each| {
					let Name = Each.get("name")?.as_str()?;

					let URL = Each.get("browser_download_url")?.as_str()?;

					Some(serde_json::json!({
						"name": Name,
						"size": Each.get("size").and_then(Value::as_u64).unwrap_or(0),
						"url": URL,
					}))
				})
				.collect()
		})
		.unwrap_or_default();

	Ok(serde_json::json!({
		"assets": Assets,
		"publishedAt": Published,
		"tag": Tag,
		"url": URL,
	}))
}

/// The first asset whose lowercased name contains a token for this machine's
/// OS and architecture: `(name, url)`, or `None` when the release ships
/// nothing for it.
///
/// The returned name is lowercased; matching is a substring test.
pub fn Platform_Asset(Assets:&[Value]) -> Option<(String, String)> {

	let OS = match std::env::consts::OS {
		"macos" => ["macos", "darwin", "osx", "apple"],

		"windows" => ["windows", "win", "msi", "exe"],

		_ => ["linux", "deb", "appimage", "rpm"],
	};

	let Arch:&[&str] = match std::env::consts::ARCH {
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

/// Where downloaded installers are kept: `~/.fcd/cache/updates`.
pub fn Cache_Directory() -> PathBuf {

	crate::IPC::WindServiceHandlers::Utilities::FiddeeRoot::Fn()
		.join("cache")
		.join("updates")
}

/// Fetch `URL` into the cache directory under `Name`, returning the file path.
///
/// The bytes are fetched whole before anything is written; the file name is
/// the last `/` segment of `Name` with spaces replaced by `-`.
///
/// # Errors
///
/// Returns `Err(String)` when the cache directory cannot be created, the HTTP
/// client cannot be built, the download fails or its body is unreadable, or
/// the write fails.
pub async fn Download_Asset(Name:&str, URL:&str) -> Result<PathBuf, String> {

	let SafeName = Name.rsplit('/').next().unwrap_or(Name).replace(' ', "-");

	let Directory = Cache_Directory();

	tokio::fs::create_dir_all(&Directory).await.map_err(|Error| {
		format!(
			"update: cache directory {} unavailable: {Error}",

			Directory.display()
		)
	})?;

	let Target = Directory.join(&SafeName);

	tokio::fs::write(
		&Target,

		&reqwest::Client::builder()
			.user_agent(format!("Land/{}", Current_Version()))
			.build()
			.map_err(|Error| format!("update: client build failed: {Error}"))?
			.get(URL)
			.send()
			.await
			.map_err(|Error| format!("update: asset download failed: {Error}"))?
			.bytes()
			.await
			.map_err(|Error| {
				format!("update: asset body unreadable: {Error}")
			})?,
	)
	.await
	.map_err(|Error| {
		format!("update: writing {} failed: {Error}", Target.display())
	})?;

	Ok(Target)
}

/// The newest file in the update cache, if any.
///
/// Returns `None` when the cache directory is unreadable or empty; ordering is
/// by file modification time.
pub fn Cached_Installer() -> Option<PathBuf> {

	std::fs::read_dir(&Cache_Directory())
		.ok()?
		.filter_map(|Each| Each.ok())
		.filter(|Each| Each.path().is_file())
		.filter_map(|Each| {
			Some((Each.metadata().ok()?.modified().ok()?, Each.path()))
		})
		.max_by(|Left, Right| Left.0.cmp(&Right.0))
		.map(|(_, Path)| Path)
}

/// Whether `Path` is inside the update cache, so `ApplyUpdate` and
/// `QuitAndInstall` never open an arbitrary file.
pub fn Is_Cached(Path:&Path) -> bool { Path.starts_with(Cache_Directory()) }

/// Open the newest cached installer after the cache-containment check.
///
/// # Errors
///
/// Returns `Err(String)` when the cache holds no installer, the chosen path is
/// outside the cache, or the platform opener rejects it.
pub fn Open_Installer() -> Result<(), String> {

	let Installer = Cached_Installer().ok_or_else(|| {
		format!(
			"update: no downloaded installer in {}",

			Cache_Directory().display()
		)
	})?;

	if !Is_Cached(&Installer) {
		return Err(format!(
			"update: {} is outside the update cache",

			Installer.display()
		));
	}

	open::that_detached(&Installer).map_err(|Error| {
		format!("update: opening {} failed: {Error}", Installer.display())
	})?;

	Ok(())
}
