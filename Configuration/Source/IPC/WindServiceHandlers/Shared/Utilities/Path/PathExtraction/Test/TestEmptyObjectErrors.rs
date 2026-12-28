//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Test::TestEmptyObjectErrors: an object with no path field is refused with the path error message

/// An object with no path field is refused with the path error message.
#[test]
fn Fn() {

	assert_eq!(
		ExtractPath(&json!({})).unwrap_err(),

		"File path must be a string or URI object with path/fsPath field"
	);
}

use serde_json::json;

use super::super::Fn::Fn as ExtractPath;
