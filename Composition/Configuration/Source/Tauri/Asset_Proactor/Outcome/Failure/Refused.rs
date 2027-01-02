//! # MountainComposition::Tauri::Asset_Proactor::Outcome::Failure::Refused: refusal before any job state existed

impl super::Struct {
	/// A refusal that happened before any job state existed.
	pub(in crate::Tauri::Asset_Proactor) fn Refused(Kind: Record_Kind, Message: String) -> Self {
		Self { Kind, Message, Report: Report::Empty() }
	}
}

use crate::Tauri::Asset_Proactor::Outcome::Report::Struct as Report;
use crate::Tauri::Asset_Proactor::Vocabulary::Record_Kind::Enum as Record_Kind;
