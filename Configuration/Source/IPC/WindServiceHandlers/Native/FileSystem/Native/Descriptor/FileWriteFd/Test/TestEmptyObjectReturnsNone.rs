//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileWriteFd::Test::TestEmptyObjectReturnsNone: an empty object carries no payload and is refused

/// An empty object carries no payload and is refused.
#[test]
fn Fn() {

	assert_eq!(ExtractBytes(&json!({})), None);
}

use serde_json::json;

use super::super::ExtractBytes::Fn as ExtractBytes;
