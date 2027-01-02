//! # MountainComposition::Tauri::Asset_Proactor::Vocabulary::Mode::As_Str: the spelling used in ledger rows and messages

impl super::Enum {
	/// The spelling used in ledger rows and messages.
	pub fn As_Str(self) -> &'static str {
		match self {
			Self::Copy => "Copy",

			Self::Materialize => "Materialize",
		}
	}
}

