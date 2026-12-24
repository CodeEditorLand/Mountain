//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Test::TestFSPathPreferredOverPath: `fsPath` wins over `path` when both are present

use serde_json::json;

use super::super::Fn::Fn as ExtractPath;

/// `fsPath` wins over `path` when both are present.
#[test]
fn Fn() {
	assert_eq!(
		ExtractPath(
			&json!({ "fsPath": "/tmp/from-fspath.txt", "path": "/tmp/from-path.txt" })
		)
		.unwrap(),
		"/tmp/from-fspath.txt"
	);
}
