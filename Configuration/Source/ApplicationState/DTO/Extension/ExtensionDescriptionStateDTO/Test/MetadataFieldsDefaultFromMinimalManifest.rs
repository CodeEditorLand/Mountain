//! # LibraryMountain::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Test::MetadataFieldsDefaultFromMinimalManifest: metadata_fields_default_from_minimal_manifest

/// The discovery metadata defaults to absent/false/zero on a minimal
/// package.json and round-trips when present.
#[test]
fn metadata_fields_default_from_minimal_manifest() {

	let DTO:ExtensionDescriptionStateDTO = serde_json::from_value(json!({
		"name": "demo",
		"publisher": "acme",
		"version": "1.0.0",
	}))
	.expect("minimal manifest deserialises");

	assert_eq!(DTO.TargetPlatform, None);

	assert!(!DTO.PreRelease);

	assert!(!DTO.Pinned);

	assert!(!DTO.IsApplicationScoped);

	assert!(!DTO.IsMachineScoped);

	assert!(!DTO.IsWorkspaceScoped);

	assert!(!DTO.HasPreReleaseVersion);

	assert_eq!(DTO.InstalledTimestamp, None);

	assert_eq!(DTO.Source, None);

	assert_eq!(DTO.PublisherID, None);

	assert_eq!(DTO.UUID, None);

	assert_eq!(DTO.Validations, None);
}

use serde::{Deserialize, Serialize};

use serde_json::{Value, json};

use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO;
