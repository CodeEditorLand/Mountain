//! # LibraryMountain::IPC::CommandRuntime::Command::File::Path: borrow the decoded path

impl super::Enum {

	/// The decoded platform-native path carried by this command.
	pub fn path(&self) -> &str {
		match self {
			Self::ReadFile { path }

			| Self::Stat { path }

			| Self::ReadDir { path }

			| Self::Exists { path }

			| Self::Realpath { path }

			| Self::WriteFile { path, .. }

			| Self::Delete { path, .. }

			| Self::Mkdir { path } => path,

			Self::Rename { source, .. }

			| Self::Move { source, .. }

			| Self::Copy { source, .. }

			| Self::CloneFile { source, .. } => source,
		}
	}
}
