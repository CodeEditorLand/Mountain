//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Asset::Safe_Asset_Segment::Fn: Safe_Asset_Segment

/// Whether one identifier/version/path segment is safe to place in a gallery
/// asset URL. Paths may contain `/` separators; no segment may contain `..`.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest) fn Fn(
	Text:&str,

	Allow_Slashes:bool,
) -> bool {

	if Text.is_empty() || Text.contains("..") {
		return false;
	}

	Text.chars().all(|Character| {
		Character.is_ascii_alphanumeric()

			|| matches!(Character, '.' | '-' | '_' | '+')

			|| (Allow_Slashes && Character == '/')
	})
}

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;
