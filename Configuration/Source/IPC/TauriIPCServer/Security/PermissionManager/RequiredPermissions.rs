//! # LibraryMountain::IPC::TauriIPCServer::Security::PermissionManager::RequiredPermissions: the permissions an operation requires, or an empty slice when none

impl SecurityPermissionManager {
	/// The permissions an operation requires, or an empty slice when none.
	/// A static table: the check runs on every envelope and most operations
	/// need no permission at all.
	pub(crate) fn Required_Permissions(
		operation: &str,
	) -> &'static [&'static str] {
		match operation {
			Store::Foundation::Vocabulary::IPC::File::Write::Const
			| Store::Foundation::Vocabulary::IPC::File::Delete::Const => &["file.write"],

			Store::Foundation::Vocabulary::IPC::Configuration::Update::Const => {
				&["config.update"]
			},

			Store::Foundation::Vocabulary::IPC::Storage::Set::Const => {
				&["storage.write"]
			},

			Store::Foundation::Vocabulary::IPC::Native::Open_External::Const => {
				&["system.external"]
			},

			// Operations not in the mapping require no special permissions by
			// default
			_ => &[],
		}
	}
}

use super::*;
