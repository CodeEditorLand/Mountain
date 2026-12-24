//! # LibraryMountain::ExtensionManagement::Gallery::Api::Download::Download_With_Options: Download_With_Options

/// Platform-aware download with pre-release and `engines.vscode`
/// compatibility filters. See `Download`.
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

	if !Requested_Version.is_empty() && !Is_Safe_Segment::Fn(Requested_Version) {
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

	let Meta:Value = Response
		.json()
		.await
		.map_err(|Error| format!("gallery: metadata unreadable: {Error}"))?;

	let Meta = match Select_Compatible_Body::Fn(
		Meta,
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

	let Bytes = Client::Fn()?
		.get(&DownloadURL)
		.send()
		.await
		.map_err(|Error| format!("gallery: download request failed: {Error}"))?
		.bytes()
		.await
		.map_err(|Error| {
			format!("gallery: download body unreadable: {Error}")
		})?;

	if let Some(Expected) = Expected_SHA256::Fn(&Meta) {
		let Actual = Sha256_Hex::Fn(&Bytes);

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

	tokio::fs::create_dir_all(&Directory)
		.await
		.map_err(|Error| format!("gallery: cache directory failed: {Error}"))?;

	let Suffix = match Platform.as_str() {
		"universal" | "" | "undefined" => String::new(),

		Other => format!("@{Other}"),
	};

	let FileName = format!("{Publisher}.{Name}-{Resolved}{Suffix}.vsix");

	let Target:PathBuf = Directory.join(&FileName);

	let Temp = Directory.join(format!(".{FileName}.{}.tmp", Unique::Fn()));

	tokio::fs::write(&Temp, &Bytes).await.map_err(|Error| {
		format!("gallery: writing {} failed: {Error}", Temp.display())
	})?;

	if let Err(First) = tokio::fs::rename(&Temp, &Target).await {
		// Windows refuses to rename onto an existing file; replace the cache
		// file once, keeping the previous content until the new write is
		// complete.
		let _ = tokio::fs::remove_file(&Target).await;

		if let Err(Second) = tokio::fs::rename(&Temp, &Target).await {
			let _ = tokio::fs::remove_file(&Temp).await;

			return Err(format!(
				"gallery: writing {} failed: {First}; retry: {Second}",
				Target.display()
			));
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

use crate::ExtensionManagement::Gallery::Api::Download::Expected_SHA256;
use crate::ExtensionManagement::Gallery::Api::Download::Sha256_Hex;
use crate::ExtensionManagement::Gallery::Options::Query_Options;
use crate::ExtensionManagement::Gallery::Platform::Target::Is_Safe_Segment;
use crate::ExtensionManagement::Gallery::Platform::Target::Preferred_Platform;
use crate::ExtensionManagement::Gallery::Transport::Client;
use crate::ExtensionManagement::Gallery::Transport::Select_Compatible_Body;
use crate::ExtensionManagement::Gallery::Transport::Unique;
use crate::ExtensionManagement::Gallery::Version::Shape::Select_Download;
