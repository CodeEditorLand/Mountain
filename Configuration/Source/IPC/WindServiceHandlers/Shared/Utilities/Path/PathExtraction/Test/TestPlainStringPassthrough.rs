//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Test::TestPlainStringPassthrough: a plain string argument is returned unchanged

use serde_json::json;

use super::super::Fn::Fn as ExtractPath;

/// A plain string argument is returned unchanged.
#[test]
fn Fn() {
	assert_eq!(ExtractPath(&json!("/tmp/plain.txt")).unwrap(), "/tmp/plain.txt");
}
