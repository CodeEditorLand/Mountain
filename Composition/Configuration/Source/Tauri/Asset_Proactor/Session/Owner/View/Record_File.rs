//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner::View::Record_File: append one row to the bounded per-file outcome ledger

impl super::super::Struct {
	/// Append one row to the bounded per-file outcome ledger.
	pub(in crate::Tauri::Asset_Proactor::Session::Owner) fn Record_File(
		&mut self,
		Record: Record,
	) {
		let _ = self.Ledger.push(Record);
	}
}

use crate::Tauri::Asset_Proactor::Outcome::Record::Struct as Record;
