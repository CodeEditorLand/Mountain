//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileWriteFd::Test::TestBufferWrapper: a `{buffer}` wrapper yields the wrapped bytes

/// A `{buffer}` wrapper yields the wrapped bytes.
#[test]
fn Fn() {

	assert_eq!(
		ExtractBytes(&json!({ "buffer": [104, 105] })),

		Some(vec![104, 105])
	);
}

use serde_json::json;

use super::super::ExtractBytes::Fn as ExtractBytes;
