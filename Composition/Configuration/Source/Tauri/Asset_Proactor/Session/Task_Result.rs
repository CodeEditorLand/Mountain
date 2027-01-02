//! # MountainComposition::Tauri::Asset_Proactor::Session::Task_Result: what one admitted Operations entry produced

/// What one admitted `Operations` entry produced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::Tauri::Asset_Proactor) enum Enum {
	Planned(Plan),

	Copied(File_Record),

	Embedded(crate::Tauri::Embedded_Assets::Summary),
}

use crate::Tauri::Asset_Plan::Plan;
use crate::Tauri::Asset_Proactor::Outcome::File_Record::Struct as File_Record;
