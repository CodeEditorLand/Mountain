//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Parse::Looks_Like_Platform::Fn: Looks_Like_Platform

/// Whether a string looks like a VS Code `TargetPlatform` value rather than a
/// category name; lets a positional `[..., category, targetPlatform]` list
/// also accept `[..., targetPlatform]` without the category slot.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest) fn Fn(
	Text:&str,
) -> bool {

	let Lower = Text.trim().to_lowercase();

	matches!(Lower.as_str(), "universal" | "undefined" | "web")

		|| ["win32-", "darwin-", "linux-", "alpine-", "freebsd-"]
			.iter()
			.any(|Prefix| Lower.starts_with(*Prefix))
}

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;
