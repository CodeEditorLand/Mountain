//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Model::Document::ModelUpdateContent::Test::ContentDeltaEventCarriesChangesWithoutContent: a delta event carries the 1-based changes and omits full `content`

/// A delta event carries the 1-based changes and omits full `content`.
#[test]
fn Fn() {

	let Changes = json!([{
		"range": {
			"endColumn": 1,
			"endLineNumber": 1,
			"startColumn": 1,
			"startLineNumber": 1
		},
		"rangeLength": 0,
		"rangeOffset": 0,
		"text": "let B = 2;\n"
	}]);

	let Event = ContentDeltaEventData(Changes.clone(), 7, true);

	assert_eq!(Event["changes"], Changes);

	assert!(Event.get("content").is_none());

	assert_eq!(Event["versionId"], json!(7));

	assert_eq!(Event["isDirty"], json!(true));
}

use serde_json::json;

use super::super::ContentDeltaEventData::Fn as ContentDeltaEventData;
