//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::DownloadUpdate: fetch installer
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: handles wire method
//!   `update:downloadUpdate`; reads `Latest_Release`, selects the asset for
//!   this machine with `Platform_Asset` and downloads it with `Download_Asset`
//!   into `~/.fcd/cache/updates/`.
//! - `MUST NOT` download when the release tag does not sort `Greater` than
//!   `Current_Version`; answers `{ notAvailable: true, type: "idle",
//!   updateType: 1 }` (mechanism: `Compare_Version` + `matches!`).
//! - On success answers `{ explicit: true, overwrite: false, type:
//!   "downloaded", update: { path, productVersion, timestamp, url, version }
//!   }`.
//! - Refuses a release with no matching asset or a failed download: `{ error:
//!   <why>, type: "idle", updateType: 1 }` (mechanism: `match` on
//!   `Option`/`Result`).
//!
//! ## Limits
//!
//! - Always returns `Ok`; feed, asset and download failures are carried in the
//!   payload's `error` field.
//! - The asset match is a case-insensitive substring test on the asset name
//!   (`Platform_Asset`), not a manifest lookup; the first match wins.

use std::cmp::Ordering;

use serde_json::{Value, json};

use super::Shared::{
	Cache::Download_Asset::Fn as Download_Asset,
	Contract::Current_Version::Fn as Current_Version,
	Version::Compare_Version::Fn as Compare_Version,
	Version::Latest_Release::Fn as Latest_Release,
	Version::Platform_Asset::Fn as Platform_Asset,
};

/// Returns the `downloaded` state with the cached installer path, or an
/// `idle` state carrying the error.
///
/// Never returns `Err`; failures are reported in the `error` field.
pub async fn Fn() -> Result<Value, String> {
	let Current = Current_Version();

	match Latest_Release().await {
		Ok(Release) => {
			let Tag = Release
				.get("tag")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			if !matches!(Compare_Version(&Tag, &Current), Ordering::Greater) {
				return Ok(json!({
					"notAvailable": true,
					"type": "idle",
					"updateType": 1,
				}));
			}

			let Assets = Release
				.get("assets")
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default();

			let (Name, URL) = match Platform_Asset(&Assets) {
				Some(Found) => Found,

				None => {
					return Ok(json!({
						"error": format!(
							"release {Tag} has no asset for {} {}",

							std::env::consts::OS,

							std::env::consts::ARCH
						),
						"type": "idle",
						"updateType": 1,
					}));
				},
			};

			match Download_Asset(&Name, &URL).await {
				Ok(Path) => {
					Ok(json!({
						"explicit": true,
						"overwrite": false,
						"type": "downloaded",
						"update": {
							"path": Path.to_string_lossy(),
							"productVersion": Tag.trim_start_matches('v'),
							"timestamp": Release.get("publishedAt").cloned().unwrap_or(Value::Null),
							"url": Release.get("url").cloned().unwrap_or(Value::Null),
							"version": Tag,
						},
					}))
				},

				Err(Why) => {
					Ok(json!({
						"error": Why,
						"type": "idle",
						"updateType": 1,
					}))
				},
			}
		},

		Err(Why) => {
			Ok(json!({
				"error": Why,
				"type": "idle",
				"updateType": 1,
			}))
		},
	}
}
