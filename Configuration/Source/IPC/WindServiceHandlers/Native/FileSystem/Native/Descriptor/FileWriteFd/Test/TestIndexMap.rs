//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileWriteFd::Test::TestIndexMap: a stringified index map yields bytes in index order

use serde_json::json;

use super::super::ExtractBytes::Fn as ExtractBytes;

/// A stringified index map yields bytes in index order.
#[test]
fn Fn() {
	assert_eq!(
		ExtractBytes(&json!({ "0": 104, "1": 105 })),
		Some(vec![104, 105])
	);
}
