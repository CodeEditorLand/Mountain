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

			Self::Delete { .. } => {
				Store::Foundation::Vocabulary::IPC::File_Delete
			},

			Self::Rename { .. } => {
				Store::Foundation::Vocabulary::IPC::File_Rename
			},

			Self::Move { .. } => Store::Foundation::Vocabulary::IPC::File_Move,

			Self::Mkdir { .. } => {
				Store::Foundation::Vocabulary::IPC::File_Mkdir
			},

			Self::Copy { .. } => Store::Foundation::Vocabulary::IPC::File_Copy,

			Self::CloneFile { .. } => {
				Store::Foundation::Vocabulary::IPC::File_Clone_File
			},
		}
	}
}
