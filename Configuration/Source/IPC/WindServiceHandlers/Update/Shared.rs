//! # Mountain::IPC::WindServiceHandlers::Update::Shared
//!
//! ## What this is
//!
//! The update feed behind `update:*`: `Current_Version` (the crate version),
//! `Latest_Release` (the newest published release from the product's release
//! feed, with its assets), `Compare_Version` (numeric segment comparison of
//! two version strings), `Platform_Asset` (the asset matching this machine's
//! OS and architecture), `Cache_Directory` and `Download_Asset` (fetch one
//! asset into `~/.fcd/cache/updates/`). `CheckForUpdates`, `IsLatestVersion`,
//! `DownloadUpdate` and `ApplyUpdate` all read through these so they never
//! disagree about what "latest" means or where a download lands.
//!
//! ## What it refuses
//!
//! - A feed that is unreachable or answers a non-release body: an error naming
//!   the step, never a fabricated "up to date".
//! - A release with no asset for this platform: an error naming the OS and
//!   architecture, never the wrong installer.
//! - A version string with no numeric leading segment: compared as zero, so a
//!   malformed tag never sorts above a real release.

use std::{
	cmp::Ordering,
	path::{Path, PathBuf},
};

use serde_json::Value;

/// The release feed the update check reads.
const Feed:&str =
	"https://api.github.com/repos/CodeEditorLand/Land/releases/latest";

/// The version of this build.
pub fn Current_Version() -> String {
	env!("CARGO_PKG_VERSION").to_string()
}

/// Compare two dotted version strings segment by segment; a leading `v` and a
/// trailing pre-release suffix are ignored.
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
pub async fn Latest_Release() -> Result<Value, String> {
	let Response = reqwest::Client::builder()
		.user_agent(format!("Land/{}", Current_Version()))
		.build()
		.map_err(|Error| format!("update: client build failed: {Error}"))?
		.get(Feed)
		.send()
		.await
		.map_err(|Error| format!("update: release feed unreachable: {Error}"))?;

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

	let Url = Body
		.get("html_url")
		.and_then(Value::as_str)
		.unwrap_or("");

	let Published = Body
		.get("published_at")
		.and_then(Value::as_str)
		.unwrap_or("");

	let Assets:Vec<Value> = Body
		.get("assets")
		.and_then(Value::as_array)
		.map(|List| {
			List.iter()
				.filter_map(|Each| {
					let Name = Each.get("name")?.as_str()?;

					let Url = Each.get("browser_download_url")?.as_str()?;

					Some(serde_json::json!({
						"name": Name,
						"url": Url,
						"size": Each.get("size").and_then(Value::as_u64).unwrap_or(0),
					}))
				})
				.collect()
		})
		.unwrap_or_default();

	Ok(serde_json::json!({
		"tag": Tag,
		"url": Url,
		"publishedAt": Published,
		"assets": Assets,
	}))
}

/// The asset whose name matches this machine's OS and architecture:
/// `{ name, url }`, or `None` when the release ships nothing for it.
pub fn Platform_Asset(Assets:&[Value]) -> Option<(String, String)> {
	let Os = match std::env::consts::OS {
		"macos" => ["macos", "darwin", "osx", "apple"],

		"windows" => ["windows", "win", "msi", "exe"],

		_ => ["linux", "deb", "appimage", "rpm"],
	};

	let Arch = match std::env::consts::ARCH {
		"aarch64" => ["aarch64", "arm64"],

		"x86_64" => ["x86_64", "x64", "amd64"],

		Other => [Other, Other],
	};

	let Lower = |Text:&str| Text.to_ascii_lowercase();

	Assets
		.iter()
		.filter_map(|Each| {
			let Name = Each.get("name")?.as_str()?;

			let Url = Each.get("url")?.as_str()?;

			let Name = Lower(Name);

			let OsMatch = Os.iter().any(|Token| Name.contains(Token));

			let ArchMatch = Arch.iter().any(|Token| Name.contains(Token));

			match OsMatch && ArchMatch {
				true => Some((Name, Url.to_string())),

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

/// Fetch `Url` into the cache directory under `Name`, returning the file path.
/// The bytes are fetched whole before anything is written.
pub async fn Download_Asset(Name:&str, Url:&str) -> Result<PathBuf, String> {
	let SafeName = Name
		.rsplit('/')
		.next()
		.unwrap_or(Name)
		.replace(' ', "-");

	let Directory = Cache_Directory();

	tokio::fs::create_dir_all(&Directory)
		.await
		.map_err(|Error| {
			format!(
				"update: cache directory {} unavailable: {Error}",
				Directory.display()
			)
		})?;

	let Bytes = reqwest::Client::builder()
		.user_agent(format!("Land/{}", Current_Version()))
		.build()
		.map_err(|Error| format!("update: client build failed: {Error}"))?
		.get(Url)
		.send()
		.await
		.map_err(|Error| format!("update: asset download failed: {Error}"))?
		.bytes()
		.await
		.map_err(|Error| format!("update: asset body unreadable: {Error}"))?;

	let Target = Directory.join(&SafeName);

	tokio::fs::write(&Target, &Bytes)
		.await
		.map_err(|Error| {
			format!("update: writing {} failed: {Error}", Target.display())
		})?;

	Ok(Target)
}

/// The newest file in the update cache, if any.
pub fn Cached_Installer() -> Option<PathBuf> {
	let Directory = Cache_Directory();

	let Entries = std::fs::read_dir(&Directory).ok()?;

	let Newest = Entries
		.filter_map(|Each| Each.ok())
		.filter(|Each| Each.path().is_file())
		.filter_map(|Each| {
			let Modified = Each.metadata().ok()?.modified().ok()?;

			Some((Modified, Each.path()))
		})
		.max_by(|Left, Right| Left.0.cmp(&Right.0));

	Newest.map(|(_, Path)| Path)
}

/// Whether `Path` is inside the update cache (so `ApplyUpdate` never opens an
/// arbitrary file).
pub fn Is_Cached(Path:&Path) -> bool {
	Path.starts_with(Cache_Directory())
}
