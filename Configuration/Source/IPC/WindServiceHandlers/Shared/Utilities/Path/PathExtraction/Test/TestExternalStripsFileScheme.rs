//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Test::TestExternalStripsFileScheme: a `file://` `external` has the scheme stripped

/// A `file://` `external` has the scheme stripped.
#[test]
fn Fn() {

	assert_eq!(ExtractPath(&json!({ "external": "file:///x" })).unwrap(), "/x");
}

use serde_json::json;

use super::super::Fn::Fn as ExtractPath;
