impl SecurityPermissionManager {

	/// The permissions an operation requires, or an empty slice when none.
	/// A static table: the check runs on every envelope and most operations
	/// need no permission at all.
	pub(crate) fn Required_Permissions(
		operation:&str,
	) -> &'static [&'static str] {
		match operation {
			Store::Foundation::Vocabulary::IPC::File_Write
			| Store::Foundation::Vocabulary::IPC::File_Delete => &["file.write"],

			Store::Foundation::Vocabulary::IPC::Configuration_Update => {
				&["config.update"]
			},

			Store::Foundation::Vocabulary::IPC::Storage_Set => {
				&["storage.write"]
			},

			Store::Foundation::Vocabulary::IPC::Native_Open_External => {
				&["system.external"]
			},

			// Operations not in the mapping require no special permissions by
			// default
			_ => &[],
		}
	}
}

use super::*;
