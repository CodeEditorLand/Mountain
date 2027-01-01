//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileWriteFd::Test::TestBareArray: a bare number array yields its bytes

/// A bare number array yields its bytes.
#[test]
fn Fn() {

	assert_eq!(ExtractBytes(&json!([104, 105])), Some(vec![104, 105]));
}

use serde_json::json;

use super::super::ExtractBytes::Fn as ExtractBytes;
