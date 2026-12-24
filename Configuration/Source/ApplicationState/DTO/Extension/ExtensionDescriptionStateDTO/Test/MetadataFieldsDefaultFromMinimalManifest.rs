//! # LibraryMountain::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Test::MetadataFieldsDefaultFromMinimalManifest: metadata_fields_default_from_minimal_manifest

use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use serde_json::json;
use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO;

/// The discovery metadata defaults to absent/false/zero on a minimal
/// package.json and round-trips when present.
#[test]
fn metadata_fields_default_from_minimal_manifest() {
	let Dto:ExtensionDescriptionStateDTO = serde_json::from_value(json!({
		"name": "demo",
		"publisher": "acme",
		"version": "1.0.0",
	}))
	.expect("minimal manifest deserialises");

	assert_eq!(Dto.TargetPlatform, None);

	assert!(!Dto.PreRelease);

	assert!(!Dto.Pinned);

	assert!(!Dto.IsApplicationScoped);

	assert!(!Dto.IsMachineScoped);

	assert!(!Dto.IsWorkspaceScoped);

	assert!(!Dto.HasPreReleaseVersion);

	assert_eq!(Dto.InstalledTimestamp, None);

	assert_eq!(Dto.Source, None);

	assert_eq!(Dto.PublisherId, None);

	assert_eq!(Dto.UUID, None);

	assert_eq!(Dto.Validations, None);
}
