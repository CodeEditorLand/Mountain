//! # LibraryMountain::IPC::ReactorCommands::Command::Wire: command to wire constant

impl super::Enum {
	/// The `Store::Foundation::Vocabulary::IPC` wire constant for this command.
	pub fn wire(&self) -> &'static str {
		match self {
			Self::ReadFile { .. } => {
				Store::Foundation::Vocabulary::IPC::File_Read_File
			},

			Self::Stat { .. } => Store::Foundation::Vocabulary::IPC::File_Stat,

			Self::ReadDir { .. } => {
				Store::Foundation::Vocabulary::IPC::File_Readdir
			},

			Self::Exists { .. } => {
				Store::Foundation::Vocabulary::IPC::File_Exists
			},

			Self::Realpath { .. } => {
				Store::Foundation::Vocabulary::IPC::File_Realpath
			},

			Self::WriteFile { .. } => {
				Store::Foundation::Vocabulary::IPC::File_Write_File
			},
		}
	}
}
