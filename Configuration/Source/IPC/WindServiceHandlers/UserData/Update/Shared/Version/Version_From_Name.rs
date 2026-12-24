//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::Shared::Version::Version_From_Name::Fn: Version_From_Name
//!

/// The first dotted numeric run in `Name` (at least two segments), if any.
///
/// This is the installer-version heuristic shared by `GetInitialState` and
/// `Cached_Installer`; a name such as `Land_1.2.3_x64-setup.exe` yields
/// `1.2.3`, while `land_amd64.deb` yields `None`.
pub fn Fn(Name:&str) -> Option<String> {
	let Bytes = Name.as_bytes();

	let mut Index = 0usize;

	while Index < Bytes.len() {
		if !Bytes[Index].is_ascii_digit() {
			Index += 1;

			continue;
		}

		let Start = Index;

		let mut Dots = 0usize;

		while Index < Bytes.len()
			&& (Bytes[Index].is_ascii_digit() || Bytes[Index] == b'.')
		{
			if Bytes[Index] == b'.' {
				Dots += 1;
			}

			Index += 1;
		}

		if Dots >= 1 {
			let Candidate =
				Name[Start..Index].trim_end_matches('.').to_string();

			if Candidate.split('.').count() >= 2 {
				return Some(Candidate);
			}
		}
	}

	None
}

use std::{
	cmp::Ordering,
	path::{Path, PathBuf},
};

use serde_json::Value;

use sha2::Digest;
