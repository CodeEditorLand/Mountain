//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileWriteFd::Test::TestIndexMapOutOfRangeReturnsNone: an index map with an index past its length is refused

/// An index map with an index past its length is refused.
#[test]
fn Fn() {

	assert_eq!(ExtractBytes(&json!({ "0": 104, "5": 105 })), None);
}

use serde_json::json;

use super::super::ExtractBytes::Fn as ExtractBytes;
