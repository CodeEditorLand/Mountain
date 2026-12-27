//! Wire-shape tests for `WorkSpaceFolderPayload`.

use super::Struct;

/// `URI` serialises as `uri` and both the canonical and legacy spellings
/// deserialise.
#[test]
fn UriFieldUsesCamelCaseWireName() {
	let Payload = Struct {
		URI:"file:///workspace".to_string(),

		Name:"workspace".to_string(),

		Index:0,
	};

	let Json = serde_json::to_value(&Payload).expect("serialise");

	assert_eq!(
		Json,
		serde_json::json!({
			"uri": "file:///workspace",
			"name": "workspace",
			"index": 0,
		})
	);

	assert!(Json.get("uRI").is_none());

	let Legacy:Struct = serde_json::from_value(serde_json::json!({
		"index": 0,
		"name": "workspace",
		"uRI": "file:///workspace",
	}))
	.expect("legacy spelling");

	assert_eq!(Legacy.URI, Payload.URI);
}
