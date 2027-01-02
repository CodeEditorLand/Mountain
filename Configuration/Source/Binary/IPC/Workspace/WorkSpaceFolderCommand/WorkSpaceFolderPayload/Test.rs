//! # LibraryMountain::Binary::IPC::Workspace::WorkSpaceFolderCommand::WorkSpaceFolderPayload::Test: wire-shape tests for `WorkSpaceFolderPayload`

/// `URI` serialises as `uri` and both the canonical and legacy spellings
/// deserialise.
#[test]
fn URIFieldUsesCamelCaseWireName() {
	let Payload = WorkSpaceFolderCommandWorkSpaceFolderPayloadRowType {
		URI: "file:///workspace".to_string(),

		Name: "workspace".to_string(),

		Index: 0,
	};

	let JSON = serde_json::to_value(&Payload).expect("serialise");

	assert_eq!(
		JSON,
		serde_json::json!({
			"uri": "file:///workspace",
			"name": "workspace",
			"index": 0,
		})
	);

	assert!(JSON.get("uRI").is_none());

	let Legacy: WorkSpaceFolderCommandWorkSpaceFolderPayloadRowType =
		serde_json::from_value(serde_json::json!({
			"index": 0,
			"name": "workspace",
			"uRI": "file:///workspace",
		}))
		.expect("legacy spelling");

	assert_eq!(Legacy.URI, Payload.URI);
}

use super::WorkSpaceFolderCommandWorkSpaceFolderPayloadRowType;
