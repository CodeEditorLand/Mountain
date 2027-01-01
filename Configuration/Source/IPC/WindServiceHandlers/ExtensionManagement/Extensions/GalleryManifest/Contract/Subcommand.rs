//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Contract::Subcommand::Fn: Subcommand

/// The subcommand after either gallery prefix.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest) fn Fn(
	Command: &str,
) -> &str {
	Command
		.strip_prefix("extensionGallery:")
		.or_else(|| Command.strip_prefix("extensionsGallery:"))
		.unwrap_or("")
}

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;
