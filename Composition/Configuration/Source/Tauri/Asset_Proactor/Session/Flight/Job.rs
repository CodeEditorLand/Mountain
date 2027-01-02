//! # MountainComposition::Tauri::Asset_Proactor::Session::Flight::Job: the job this flight belongs to

impl super::Struct {
	pub(in crate::Tauri::Asset_Proactor) fn Job(&self) -> Option<u64> {
		match self.Kind {
			Flight_Kind::Plan_Only { .. } => None,

			Flight_Kind::Job_Plan { Job }
			| Flight_Kind::Job_File { Job, .. }
			| Flight_Kind::Job_Embed { Job } => Some(Job),
		}
	}
}

use crate::Tauri::Asset_Proactor::Session::Flight_Kind::Enum as Flight_Kind;
