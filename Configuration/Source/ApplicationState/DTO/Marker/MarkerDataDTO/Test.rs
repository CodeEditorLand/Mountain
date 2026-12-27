//! Wire-shape tests for `MarkerDataDTO`.

use super::Struct;

/// `ModelVersionID` serialises as `modelVersionId` (VS Code `IMarkerData`) and
/// both the canonical and legacy spellings deserialise.
#[test]
fn ModelVersionIDFieldUsesCamelCaseWireName() {
	let Marker = Struct {
		Severity:8,

		Message:"message".to_string(),

		StartLineNumber:1,

		StartColumn:1,

		EndLineNumber:1,

		EndColumn:2,

		ModelVersionID:Some(7),
		..Default::default()
	};

	let JSON = serde_json::to_value(&Marker).expect("serialise");

	assert_eq!(JSON.get("modelVersionId"), Some(&serde_json::json!(7)));

	assert!(JSON.get("modelVersionID").is_none());

	let Legacy:Struct = serde_json::from_value(serde_json::json!({
		"endColumn": 2,
		"endLineNumber": 1,
		"message": "message",
		"modelVersionID": 7,
		"severity": 8,
		"startColumn": 1,
		"startLineNumber": 1,
	}))
	.expect("legacy spelling");

	assert_eq!(Legacy.ModelVersionID, Some(7));
}
