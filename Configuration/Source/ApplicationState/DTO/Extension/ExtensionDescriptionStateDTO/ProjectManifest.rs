//! # LibraryMountain::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ProjectManifest: project the shared manifest snapshot into a description

impl ExtensionExtensionDescriptionStateDTO {
	/// Builds a description from the one shared
	/// `Hosted::ExtensionManifest::Parse::Fn` snapshot: neutral discovery defaults
	/// first, then every manifest-derived field through `ApplyManifest`.
	/// Live scanning and cache hydration both project from that snapshot, so
	/// no caller deserialises a raw `package.json` value straight into the
	/// DTO and no manifest field is parsed twice.
	pub fn ProjectManifest(
		Parsed: &Hosted::ExtensionManifest::Manifest::Struct,
	) -> Self {
		let mut Description = Self::default();

		Description.ApplyManifest(Parsed);

		Description
	}
}

use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO;
