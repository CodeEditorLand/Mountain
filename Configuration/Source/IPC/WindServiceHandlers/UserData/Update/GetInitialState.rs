//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::GetInitialState: initial update state
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: handles wire method
//!   `update:_getInitialState`; returns `{ type: "downloaded", explicit: false,
//!   overwrite: false, update: { path, productVersion, version } }` when the
//!   update cache holds an installer whose file-name version sorts `Greater`
//!   than the running version, and `{ type: "idle", updateType: 1 }` otherwise.
//! - `MUST` derive the staged installer from `Cached_Installer` and the version
//!   from the first dotted numeric run in its file name; a cache file whose
//!   version cannot be read or is not newer never reports an update.
//!
//! ## Limits
//!
//! - Always returns `Ok`; it does not read the release feed, so it reports a
//!   previously downloaded installer only, not an available online release.
//! - Version detection is file-name based, not manifest based.

/// Returns the staged-installer state or the idle state.
pub async fn Fn() -> Result<Value, String> {

	dev_log!("update", "update:_getInitialState");

	let Idle = json!({ "type": "idle", "updateType": 1 });

	let Some(Installer) = Cached_Installer() else {
		return Ok(Idle);
	};

	let Some(Name) = Installer.file_name().and_then(|Name| Name.to_str())

	else {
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

	use super::*;
}

use std::cmp::Ordering;

use serde_json::{Value, json};

use super::Shared::{
	Cache::Cached_Installer::Fn as Cached_Installer,
	Contract::Current_Version::Fn as Current_Version,
	Version::{
		Compare_Version::Fn as Compare_Version,
		Version_From_Name::Fn as Version_From_Name,
	},
};
