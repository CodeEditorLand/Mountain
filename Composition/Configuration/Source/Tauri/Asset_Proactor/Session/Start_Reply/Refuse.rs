//! # MountainComposition::Tauri::Asset_Proactor::Session::Start_Reply::Refuse: send a typed refusal through the waiting reply channel

impl super::Enum {
	pub(in crate::Tauri::Asset_Proactor) fn Refuse(self, Failure: Failure) {
		match self {
			Self::Wait(Tx) => {
				let _ = Tx.send(Err(Failure));
			},

			Self::Detached(Tx) => {
				let _ = Tx.send(Err(Failure));
			},
		}
	}
}

use crate::Tauri::Asset_Proactor::Outcome::Failure::Struct as Failure;
