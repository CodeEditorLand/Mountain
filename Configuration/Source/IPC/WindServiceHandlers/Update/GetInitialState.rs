//! # LibraryMountain::IPC::WindServiceHandlers::Update::GetInitialState: initial update state
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: handles wire method
//!   `update:_getInitialState`; returns `{ type: "downloaded", explicit: false,
//!   overwrite: false, update: { path, productVersion, version } }` when the
//!   update cache holds an installer whose file-name version sorts `Greater`
//!   than the running version, and `{ type: "idle", updateType: 1 }`
//!   otherwise.
//! - `MUST` derive the staged installer from `Cached_Installer` and the version
//!   from the first dotted numeric run in its file name; a cache file whose
//!   version cannot be read or is not newer never reports an update.
//!
//! ## Limits
//!
//! - Always returns `Ok`; it does not read the release feed, so it reports a
//!   previously downloaded installer only, not an available online release.
//! - Version detection is file-name based, not manifest based.

use std::cmp::Ordering;

use serde_json::{Value, json};

use super::Shared::{Cached_Installer, Compare_Version, Current_Version};

/// The first dotted numeric run in `Name` (at least two segments), if any.
fn Version_From_Name(Name:&str) -> Option<String> {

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

/// Returns the staged-installer state or the idle state.
pub async fn Fn() -> Result<Value, String> {

	dev_log!("update", "update:_getInitialState");

	let Idle = json!({ "type": "idle", "updateType": 1 });

	let Some(Installer) = Cached_Installer() else {
		return Ok(Idle);
	};

	let Some(Name) = Installer.file_name().and_then(|Name| Name.to_str()) else {
		return Ok(Idle);
	};

	let Some(Version) = Version_From_Name(Name) else {
		return Ok(Idle);
	};

	if Compare_Version(&Version, &Current_Version()) != Ordering::Greater {
		return Ok(Idle);
	}

	Ok(json!({
		"explicit": false,
		"overwrite": false,
		"type": "downloaded",
		"update": {
			"path": Installer.to_string_lossy(),
			"productVersion": Version,
			"version": Version,
		},
	}))
}

#[cfg(test)]
mod Test {
	use super::*;

	/// The version is the first dotted numeric run in the installer name.
	#[test]
	fn version_from_name_reads_dotted_number() {
		assert_eq!(
			Version_From_Name("Land_1.2.3_x64-setup.exe"),

			Some("1.2.3".to_string())
		);

		assert_eq!(
			Version_From_Name("land_0.4.0_amd64.deb"),

			Some("0.4.0".to_string())
		);

		assert_eq!(Version_From_Name("land_amd64.deb"), None);
	}
}
