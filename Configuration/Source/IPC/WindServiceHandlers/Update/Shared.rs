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
//! - `Cached_Installer() -> Option<PathBuf>`: the cached installer with the
//!   highest version parsed from its file name (newest modification time
//!   breaks ties); unversioned files are used only when no versioned file
//!   exists, again by newest modification time.
//! - `Is_Cached(&Path) -> bool`: whether the canonical path (falling back to a
//!   lexical check when canonicalisation fails) starts with the cache
//!   directory.
//! - `Version_From_Name(&str) -> Option<String>`: the first dotted numeric run
//!   (at least two segments) in an installer file name.
//! - `Verify_Installer(&Path) -> Result<(), String>`: refuses a path outside
//!   the cache, a checksum sidecar passed as an installer, a
//!   missing/non-file/empty installer, and a package whose optional
//!   `<name>.sha256` sidecar does not match the file's SHA-256.
//! - `Open_Installer() -> Result<PathBuf, String>`: selects the highest
//!   versioned cached installer, refuses one whose parsed version is not newer
//!   than `Current_Version`, verifies it and opens it with the platform opener;
//!   refuses an empty cache, a non-newer installer, a failed verification or an
//!   opener failure.
//! - `Open_Installer_Path(&Path) -> Result<(), String>`: verifies a specific
//!   cache path (no version comparison) and opens it; used by
//!   `_applySpecificUpdate` after staging.
//! - `MUST` route every update handler through these helpers so they agree on
//!   what "latest" means and where a download lands.
//! - Refuses a feed that is unreachable, non-success or without `tag_name` with
//!   `Err(String)` naming the step (mechanism: `map_err`/`ok_or_else`).
//!
//! ## Limits
//!
//! - `Download_Asset` refuses a non-success HTTP status before writing the
//!   body.
//! - `Download_Asset` does not compare the body length with the release
//!   asset's `size`, so a truncated non-empty download is only caught by the
//!   optional `.sha256` sidecar check in `Verify_Installer`.
//! - `Platform_Asset` matches by substring and takes the first hit; it does not
//!   verify that the asset is a runnable installer.
//! - `Cached_Installer` parses versions from file names; a release asset whose
//!   name carries no dotted version falls back to modification-time ordering.
//!   Unreadable entries are ignored.
//! - Installer verification is the cache-containment/non-empty check plus an
//!   optional `<name>.sha256` sidecar. The GitHub release feed carries no
//!   manifest checksum or signature, so a package without a sidecar is not
//!   cryptographically verified.

use std::{
	cmp::Ordering,
	path::{Path, PathBuf},
};

use serde_json::Value;

use sha2::Digest;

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

	let Response = reqwest::Client::builder()
		.user_agent(format!("Land/{}", Current_Version()))
		.build()
		.map_err(|Error| format!("update: client build failed: {Error}"))?
		.get(URL)
		.send()
		.await
		.map_err(|Error| format!("update: asset download failed: {Error}"))?;

	if !Response.status().is_success() {
		return Err(format!(
			"update: asset download answered {}",
			Response.status()
		));
	}

	let Body = Response.bytes().await.map_err(|Error| {
		format!("update: asset body unreadable: {Error}")
	})?;

	tokio::fs::write(&Target, &Body).await.map_err(|Error| {
		format!("update: writing {} failed: {Error}", Target.display())
	})?;

	Ok(Target)
}

/// The first dotted numeric run in `Name` (at least two segments), if any.
///
/// This is the installer-version heuristic shared by `GetInitialState` and
/// `Cached_Installer`; a name such as `Land_1.2.3_x64-setup.exe` yields
/// `1.2.3`, while `land_amd64.deb` yields `None`.
pub fn Version_From_Name(Name:&str) -> Option<String> {
	let Bytes = Name.as_bytes();

	let mut Index = 0usize;

	while Index < Bytes.len() {
		if !Bytes[Index].is_ascii_digit() {
			Index += 1;

			continue;
		}

		let Start = Index;

		let mut Dots = 0usize;

		while Index < Bytes.len()
			&& (Bytes[Index].is_ascii_digit() || Bytes[Index] == b'.')
		{
			if Bytes[Index] == b'.' {
				Dots += 1;
			}

			Index += 1;
		}

		if Dots >= 1 {
			let Candidate =
				Name[Start..Index].trim_end_matches('.').to_string();

			if Candidate.split('.').count() >= 2 {
				return Some(Candidate);
			}
		}
	}

	None
}

/// The cached installer with the highest version parsed from its file name.
///
/// Versioned files win over unversioned ones; equal versions and unversioned
/// files are ordered by modification time (newest first). Returns `None` when
/// the cache directory is unreadable or empty.
pub fn Cached_Installer() -> Option<PathBuf> {
	let mut Best:Option<(Option<String>, std::time::SystemTime, PathBuf)> =
		None;

	for Entry in std::fs::read_dir(&Cache_Directory()).ok()? {
		let Ok(Entry) = Entry else { continue };

		let Path = Entry.path();

		if !Path.is_file() {
			continue;
		}

		// A `<name>.sha256` sidecar is verification metadata, never an
		// installer, even when its name carries a version-like run.
		if Path
			.extension()
			.and_then(|Extension| Extension.to_str())
			.map(|Extension| Extension.eq_ignore_ascii_case("sha256"))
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
			.and_then(Version_From_Name);

		let Candidate = (Version, Modified, Path);

		let Wins = match &Best {
			None => true,

			Some(Current) => match (&Candidate.0, &Current.0) {
				(Some(Left), Some(Right)) => {
					match Compare_Version(Left, Right) {
						Ordering::Greater => true,

						Ordering::Less => false,

						Ordering::Equal => Candidate.1 > Current.1,
					}
				},

				(Some(_), None) => true,

				(None, Some(_)) => false,

				(None, None) => Candidate.1 > Current.1,
			},
		};

		if Wins {
			Best = Some(Candidate);
		}
	}

	Best.map(|(_, _, Path)| Path)
}

/// Whether `Path` is inside the update cache, so `ApplyUpdate` and
/// `QuitAndInstall` never open an arbitrary file.
///
/// Both paths are canonicalised when possible so `..` segments and symlinks
/// cannot escape the cache; a lexical prefix check is the fallback when the
/// cache or target does not exist yet.
pub fn Is_Cached(Path:&Path) -> bool {
	let Directory = Cache_Directory();

	match (std::fs::canonicalize(Path), std::fs::canonicalize(&Directory)) {
		(Ok(Resolved), Ok(Root)) => Resolved.starts_with(Root),

		_ => Path.starts_with(Directory),
	}
}

/// Verify that `Path` is a non-empty file inside the update cache and, when a
/// `<name>.sha256` sidecar exists next to it, that its SHA-256 digest matches
/// the sidecar's first whitespace-separated token.
///
/// # Errors
///
/// Returns `Err(String)` when the path is outside the cache, unreadable, not a
/// file, empty, or fails the optional sidecar digest check.
pub fn Verify_Installer(Path:&Path) -> Result<(), String> {
	if !Is_Cached(Path) {
		return Err(format!(
			"update: {} is outside the update cache",
			Path.display()
		));
	}

	if Path
		.extension()
		.and_then(|Extension| Extension.to_str())
		.map(|Extension| Extension.eq_ignore_ascii_case("sha256"))
		.unwrap_or(false)
	{
		return Err(format!(
			"update: {} is a checksum sidecar, not an installer",
			Path.display()
		));
	}

	let Metadata = std::fs::metadata(Path).map_err(|Error| {
		format!(
			"update: installer {} is not readable: {Error}",
			Path.display()
		)
	})?;

	if !Metadata.is_file() {
		return Err(format!("update: {} is not a file", Path.display()));
	}

	if Metadata.len() == 0 {
		return Err(format!("update: installer {} is empty", Path.display()));
	}

	let mut SidecarName = Path
		.file_name()
		.map(|Name| Name.to_os_string())
		.unwrap_or_default();

	SidecarName.push(".sha256");

	let Sidecar = Path.with_file_name(SidecarName);

	if Sidecar.is_file() {
		let Text = std::fs::read_to_string(&Sidecar).map_err(|Error| {
			format!(
				"update: checksum sidecar {} is unreadable: {Error}",
				Sidecar.display()
			)
		})?;

		let Expected = Text
			.split_whitespace()
			.next()
			.unwrap_or("")
			.to_ascii_lowercase();

		let Bytes = std::fs::read(Path).map_err(|Error| {
			format!(
				"update: installer {} is unreadable: {Error}",
				Path.display()
			)
		})?;

		let Actual = hex::encode(sha2::Sha256::digest(&Bytes));

		if Expected.is_empty() || Actual != Expected {
			return Err(format!(
				"update: installer {} failed SHA-256 verification \
				 (expected {}, got {})",
				Path.display(),
				Expected,
				Actual
			));
		}
	}

	Ok(())
}

/// Open the highest-version cached installer after verifying it and checking
/// that its parsed version is newer than the running build.
///
/// # Errors
///
/// Returns `Err(String)` when the cache holds no installer, the selected
/// installer is not newer than `Current_Version`, verification fails, or the
/// platform opener rejects it.
pub fn Open_Installer() -> Result<PathBuf, String> {
	let Installer = Cached_Installer().ok_or_else(|| {
		format!(
			"update: no downloaded installer in {}",
			Cache_Directory().display()
		)
	})?;

	Verify_Installer(&Installer)?;

	if let Some(Version) = Installer
		.file_name()
		.and_then(|Name| Name.to_str())
		.and_then(Version_From_Name)
	{
		if !matches!(
			Compare_Version(&Version, &Current_Version()),
			Ordering::Greater
		) {
			return Err(format!(
				"update: cached installer {} version {} is not newer than {}",
				Installer.display(),
				Version,
				Current_Version()
			));
		}
	}

	open::that_detached(&Installer).map_err(|Error| {
		format!("update: opening {} failed: {Error}", Installer.display())
	})?;

	Ok(Installer)
}

/// Verify a specific cache path (without a version comparison) and open it.
///
/// Used by `_applySpecificUpdate` after the caller's package is staged in the
/// cache, so a user-chosen reinstall of the same version is allowed while
/// containment and the optional checksum sidecar still apply.
///
/// # Errors
///
/// Returns `Err(String)` when verification fails or the platform opener
/// rejects the path.
pub fn Open_Installer_Path(Path:&Path) -> Result<(), String> {
	Verify_Installer(Path)?;

	open::that_detached(Path).map_err(|Error| {
		format!("update: opening {} failed: {Error}", Path.display())
	})?;

	Ok(())
}
