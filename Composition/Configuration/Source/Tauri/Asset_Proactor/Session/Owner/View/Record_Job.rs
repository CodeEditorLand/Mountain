//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner::View::Record_Job: append one row to the bounded job outcome ledger

impl super::super::Struct {
	/// Append one row to the bounded job outcome ledger.
	pub(in crate::Tauri::Asset_Proactor::Session::Owner) fn Record_Job(
		&mut self,
		Record: Job_Record,
	) {
		let _ = self.Job_Ledger.push(Record);
	}
}

use crate::Tauri::Asset_Proactor::Outcome::Job_Record::Struct as Job_Record;
