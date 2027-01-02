//! # MountainComposition::Tauri::Asset_Proactor::Vocabulary::Lane::As_Str: the spelling used in capacity messages

impl super::Enum {
	/// The spelling used in capacity messages.
	pub fn As_Str(self) -> &'static str {
		match self {
			Self::Copy => "Copy",

			Self::Stage => "Stage",
		}
	}
}
