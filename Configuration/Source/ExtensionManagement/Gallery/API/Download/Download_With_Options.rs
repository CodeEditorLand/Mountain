//! # LibraryMountain::ExtensionManagement::Gallery::API::Download::Download_With_Options: Download_With_Options

/// Platform-aware download with pre-release and `engines.vscode`
/// compatibility filters. See `Download`. The cache write is staged through a
/// hidden sibling temp file; when replacing an existing cache file fails on
/// the direct rename (Windows), the previous file is moved to a hidden backup
/// and restored if the new file cannot be renamed into place.
///
/// # Errors
///
/// Same as `Download`, plus a checksum mismatch error when the registry
/// publishes a SHA-256 for the selected version and the downloaded bytes do
/// not match it.
pub async fn Fn(
	Identifier:&str,

	Version:&str,

	TargetPlatform:&str,

	Options:&Query_Options::Struct,
) -> Result<Value, String> {
	let Trimmed = Identifier.trim();

	let (Publisher, Name) = match Trimmed.split_once('.') {
		Some(Pair) => Pair,

		None => {
			return Err(format!(
				"gallery: download needs a `publisher.name` identifier (got \
				 `{Identifier}`)"
			));
		},
	};

	if !Is_Safe_Segment::Fn(Publisher) || !Is_Safe_Segment::Fn(Name) {
		return Err(format!(
			"gallery: unsafe extension identifier `{Identifier}`"
		));
	}

	let Requested_Version = Version.trim();

	if !Requested_Version.is_empty() && !Is_Safe_Segment::Fn(Requested_Version)
	{
		return Err(format!(
			"gallery: unsafe version `{Requested_Version}` for `{Identifier}`"
		));
	}

	let MetaURL = match Requested_Version.is_empty() {
		true => {
			format!(
				"{}/{Publisher}/{Name}/latest",
				Common::Probe::Gallery::Service
			)
		},

		false => {
			format!(
				"{}/{Publisher}/{Name}/{Requested_Version}",
				Common::Probe::Gallery::Service
			)
		},
	};

	let Requested_Platform = Preferred_Platform::Fn(TargetPlatform);

	let mut Response =
		Client::Fn()?.get(&MetaURL).send().await.map_err(|Error| {
			format!("gallery: metadata request failed: {Error}")
		})?;

	if !Response.status().is_success() && Requested_Platform != "universal" {
		let PlatformURL = match Requested_Version.is_empty() {
			true => {
				format!(
					"{}/{Publisher}/{Name}/{Requested_Platform}/latest",
					Common::Probe::Gallery::Service
				)
			},

			false => {
				format!(
					"{}/{Publisher}/{Name}/{Requested_Platform}/{Requested_Version}",
					Common::Probe::Gallery::Service
				)
			},
		};

		if let Ok(Retry) = Client::Fn()?.get(&PlatformURL).send().await {
			if Retry.status().is_success() {
				Response = Retry;
			}
		}
	}

	if !Response.status().is_success() {
		return Err(format!(
			"gallery: metadata answered {} for `{Identifier}`",
			Response.status()
		));
	}

	let Meta = match Select_Compatible_Body::Fn(
		{
			let Eliminated:Value = Response.json().await.map_err(|Error| {
				format!("gallery: metadata unreadable: {Error}")
			})?;

			Eliminated
		},
		Publisher,
		Name,
		&Requested_Platform,
		Options,
	)
	.await
	{
		Some(Meta) => Meta,

		None => {
			return Err(format!(
				"gallery: no version of `{Identifier}` satisfies the requested \
				 pre-release/compatibility constraints"
			));
		},
	};

	let (DownloadURL, Platform) = Select_Download::Fn(&Meta, TargetPlatform)
		.map_err(|Error| format!("{Error} for `{Identifier}`"))?;

	let Resolved = Meta
		.get("version")
		.and_then(Value::as_str)
		.unwrap_or(Requested_Version)
		.to_string();

	if Resolved.is_empty() || !Is_Safe_Segment::Fn(&Resolved) {
		return Err(format!(
			"gallery: unsafe resolved version for `{Identifier}`"
		));
	}

	let Bytes = M!((Client::Fn()?
		.get(&DownloadURL)
		.send()
		.await) |> Context("gallery: download request failed"))?
	.bytes()
	.await
	.map_err(|Error| format!("gallery: download body unreadable: {Error}"))?;

	if let Some(Expected) = Expected_SHA256::Fn(&Meta) {
		let Actual = SHA256_Hex::Fn(&Bytes);

		if !Actual.eq_ignore_ascii_case(&Expected) {
			return Err(format!(
				"gallery: checksum mismatch for `{Identifier}` v{Resolved}: \
				 expected {Expected}, got {Actual}"
			));
		}
	}

	let Directory =
		crate::IPC::WindServiceHandlers::Shared::Utilities::Path::FiddeeRoot::Fn()
			.join("cache")
			.join("extensions");

	M!((tokio::fs::create_dir_all(&Directory)
		.await) |> Context("gallery: cache directory failed"))?;

	let Suffix = match Platform.as_str() {
		"universal" | "" | "undefined" => String::new(),

		Other => format!("@{Other}"),
	};

	let FileName = format!("{Publisher}.{Name}-{Resolved}{Suffix}.vsix");

	let Target:PathBuf = Directory.join(&FileName);

	let Temp = Directory.join(format!(".{FileName}.{}.tmp", Unique::Fn()));

	if let Err(Error) = tokio::fs::write(&Temp, &Bytes).await {
		let _ = tokio::fs::remove_file(&Temp).await;

		return Err(format!(
			"gallery: writing {} failed: {Error}",
			Temp.display()
		));
	}

	if let Err(First) = tokio::fs::rename(&Temp, &Target).await {
		// Windows refuses to rename onto an existing file; replace the cache
		// file once. Move the previous file to a hidden sibling backup first
		// (instead of deleting it), then put the new file in place; restore
		// the backup if the second rename fails so a failed replace never
		// leaves the cache empty.
		let Backup =
			Directory.join(format!(".{FileName}.{}.backup", Unique::Fn()));

		let Had_Previous = match tokio::fs::rename(&Target, &Backup).await {
			Ok(()) => true,

			Err(Error) if Error.kind() == std::io::ErrorKind::NotFound => false,

			Err(Error) => {
				let _ = tokio::fs::remove_file(&Temp).await;

				return Err(format!(
					"gallery: moving previous {} aside failed: {First}; backup: {Error}",
					Target.display()
				));
			},
		};

		if let Err(Second) = tokio::fs::rename(&Temp, &Target).await {
			let mut Rollback:Option<String> = None;

			if Had_Previous {
				if let Err(Error) = tokio::fs::rename(&Backup, &Target).await {
					Rollback = Some(format!(
						"; restoring backup {} failed: {Error}",
						Backup.display()
					));
				}
			}

			let _ = tokio::fs::remove_file(&Temp).await;

			return Err(format!(
				"gallery: writing {} failed: {First}; retry: {Second}{}",
				Target.display(),
				Rollback.unwrap_or_default()
			));
		}

		if Had_Previous {
			// Best effort: a stale hidden backup is not a cache entry and the
			// next successful download does not depend on it.
			let _ = tokio::fs::remove_file(&Backup).await;
		}
	}

	Ok(crate::VSCode::base::common::uri::URI::file::Fn(
		Target.to_string_lossy().to_string(),
	))
}

use std::{
	cmp::Ordering,
	path::PathBuf,
	sync::{
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	},
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::{Map, Value, json};

use crate::ExtensionManagement::Gallery::{
	API::Download::{Expected_SHA256, SHA256_Hex},
	Options::Query_Options,
	Platform::Target::{Is_Safe_Segment, Preferred_Platform},
	Transport::{Client, Select_Compatible_Body, Unique},
	Version::Shape::Select_Download,
};
