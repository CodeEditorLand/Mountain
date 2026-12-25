//! # LibraryMountain::IPC::ReactorCommands::Command::Path: borrow the decoded path

impl super::Enum {
	/// The decoded platform-native path carried by this command.
	pub fn path(&self) -> &str {
		match self {
			Self::ReadFile { path }
			| Self::Stat { path }
			| Self::ReadDir { path } => path,
		}
	}
}
