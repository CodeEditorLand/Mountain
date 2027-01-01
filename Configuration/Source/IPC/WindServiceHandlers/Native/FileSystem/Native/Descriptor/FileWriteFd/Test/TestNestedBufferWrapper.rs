//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileWriteFd::Test::TestNestedBufferWrapper: nested `{buffer}` wrappers unwrap recursively

/// Nested `{buffer}` wrappers unwrap recursively.
#[test]
fn Fn() {

	assert_eq!(
		ExtractBytes(&json!({ "buffer": { "buffer": [104, 105] } })),

		Some(vec![104, 105])
	);
}

use serde_json::json;

use super::super::ExtractBytes::Fn as ExtractBytes;
