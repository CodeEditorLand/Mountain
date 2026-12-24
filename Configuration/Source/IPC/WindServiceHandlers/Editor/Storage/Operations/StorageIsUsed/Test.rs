//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Storage::Operations::StorageIsUsed::Test: storage:isUsed tests
//!

use super::Contains::Fn as Contains;

/// A path equal to or below a storage directory is in use; a sibling is
/// not.
#[test]
fn contains_checks_directory_boundary() {
	assert!(Contains(
		"c:/app/User/globalStorage/global.json",
		"c:/app/User/globalStorage"
	));

	assert!(Contains(
		"c:/app/User/globalStorage",
		"c:/app/User/globalStorage/"
	));

	assert!(!Contains(
		"c:/app/User/globalStorage-old/global.json",
		"c:/app/User/globalStorage"
	));

	assert!(!Contains("c:/app/User/global.json", ""));
}
