//! # LibraryMountain::IPC::ReactorCommands::Command::Path: borrow the decoded path

impl super::Enum {
	/// The decoded platform-native path carried by this command.
	pub fn path(&self) -> &str {
		match self {
			Self::ReadFile { path }
			| Self::Stat { path }
			| Self::ReadDir { path }
			| Self::Exists { path }
			| Self::Realpath { path }
			| Self::WriteFile { path, .. } => path,
		}
	}
}
