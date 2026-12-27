//! Wire-shape tests for `MarkerDataDTO`.

use super::Struct;

/// `ModelVersionID` serialises as `modelVersionId` (VS Code `IMarkerData`) and
/// both the canonical and legacy spellings deserialise.
#[test]
fn ModelVersionIdFieldUsesCamelCaseWireName() {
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

	let Json = serde_json::to_value(&Marker).expect("serialise");

	assert_eq!(Json.get("modelVersionId"), Some(&serde_json::json!(7)));

	assert!(Json.get("modelVersionID").is_none());

	let Legacy:Struct = serde_json::from_value(serde_json::json!({
		"severity": 8,
		"message": "message",
		"startLineNumber": 1,
		"startColumn": 1,
		"endLineNumber": 1,
		"endColumn": 2,
		"modelVersionID": 7,
	}))
	.expect("legacy spelling");

	assert_eq!(Legacy.ModelVersionID, Some(7));
}
