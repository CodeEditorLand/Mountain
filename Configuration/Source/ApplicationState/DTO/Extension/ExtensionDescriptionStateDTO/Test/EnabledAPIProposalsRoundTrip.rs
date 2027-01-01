//! # LibraryMountain::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Test::EnabledAPIProposalsRoundTrip: enabled_api_proposals_round_trip

/// `enabledApiProposals` is read from package.json and always serialised as an
/// array: declared names survive, an explicit empty array survives, and an
/// absent key becomes `[]` so the extension host never sees `undefined`.
#[test]
fn enabled_api_proposals_round_trip() {
	let Declared: ExtensionDescriptionStateDTO =
		serde_json::from_value(json!({
			"enabledApiProposals": ["workspaceFolderLocations", "extensionsAny"],
			"name": "git",
			"publisher": "vscode",
			"version": "10.0.0",
		}))
		.expect("manifest with proposals deserialises");

	assert_eq!(
		Declared.EnabledAPIProposals,
		vec![
			"workspaceFolderLocations".to_string(),
			"extensionsAny".to_string()
		]
	);

	assert_eq!(
		serde_json::to_value(&Declared)
			.expect("serialise DTO")
			.get("enabledApiProposals"),
		Some(&json!(["workspaceFolderLocations", "extensionsAny"]))
	);

	let Empty: ExtensionDescriptionStateDTO = serde_json::from_value(json!({
		"enabledApiProposals": [],
		"name": "emmet",
		"publisher": "vscode",
		"version": "10.0.0",
	}))
	.expect("manifest with empty proposals deserialises");

	assert!(Empty.EnabledAPIProposals.is_empty());

	assert_eq!(
		serde_json::to_value(&Empty)
			.expect("serialise DTO")
			.get("enabledApiProposals"),
		Some(&json!([]))
	);

	let Absent: ExtensionDescriptionStateDTO = serde_json::from_value(json!({
		"name": "bat",
		"publisher": "vscode",
		"version": "10.0.0",
	}))
	.expect("manifest without proposals deserialises");

	assert!(Absent.EnabledAPIProposals.is_empty());

	assert_eq!(
		serde_json::to_value(&Absent)
			.expect("serialise DTO")
			.get("enabledApiProposals"),
		Some(&json!([]))
	);
}

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO;
