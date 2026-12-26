//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Test::TestNumericInputErrors: a numeric argument is refused with the path error message

/// A numeric argument is refused with the path error message.
#[test]
fn Fn() {

	assert_eq!(
		ExtractPath(&json!(42)).unwrap_err(),

		"File path must be a string or URI object with path/fsPath field"
	);
}

use serde_json::json;

use super::super::Fn::Fn as ExtractPath;
