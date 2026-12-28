//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Test::TestPathPercentDecoding: a percent-encoded `path` is decoded as UTF-8

/// A percent-encoded `path` is decoded as UTF-8.
#[test]
fn Fn() {

	assert_eq!(
		ExtractPath(&json!({ "path": "/tmp/caf%C3%A9%20menu.txt" })).unwrap(),

		"/tmp/café menu.txt"
	);
}

use serde_json::json;

use super::super::Fn::Fn as ExtractPath;
