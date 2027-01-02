//! # LibraryMountain::ExtensionManagement::Gallery::Version::Shape::Select_Download: Select_Download

/// Selects the download URL for `Wanted` (or the host platform) from a detail
/// response: the registry's `downloads` map names platform-specific assets and
/// `files.download` is the universal fallback.
pub(in crate::ExtensionManagement::Gallery) fn Fn(
	Meta: &Value,

	Wanted: &str,
) -> Result<(String, String), String> {
	let Preferred =
		Hosted::ExtensionCompatibility::TargetPlatform::Preferred_Platform::Fn(
			Wanted,
		);

	if Preferred != "universal" {
		if let Some(URL) = Meta
			.get("downloads")
			.and_then(|Downloads| Downloads.get(Preferred.as_str()))
			.and_then(Value::as_str)
		{
			if !URL.is_empty() {
				return Ok((URL.to_string(), Preferred));
			}
		}
	}

	let URL = Meta
		.get("files")
		.and_then(|Files| Files.get("download"))
		.and_then(Value::as_str)
		.unwrap_or("");

	if URL.is_empty() {
		return Err(String::from("gallery: extension has no download asset"));
	}

	let Platform = Meta
		.get("targetPlatform")
		.and_then(Value::as_str)
		.filter(|Each| {
			Hosted::ExtensionCompatibility::TargetPlatform::Is_Safe_Registry_Segment::Fn(*Each)
		})
		.unwrap_or("universal");

	// `files.download` on a platform-specific body belongs to that body's
	// platform. Never hand back another OS/arch build when the caller asked
	// for a concrete platform and the body has no `downloads` entry for it.
	if Preferred != "universal"
		&& !matches!(Platform, "universal" | "undefined")
		&& Platform != Preferred
	{
		return Err(format!(
			"gallery: registry asset is for target platform `{Platform}`, \
			 not the requested `{Preferred}`"
		));
	}

	Ok((URL.to_string(), Platform.to_string()))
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
