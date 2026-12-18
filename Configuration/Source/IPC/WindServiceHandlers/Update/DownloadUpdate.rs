//! # Mountain::IPC::WindServiceHandlers::Update::DownloadUpdate
//!
//! ## What this is
//!
//! Wire method `update:downloadUpdate`: reads the newest release, picks the
//! asset for this machine's OS and architecture and downloads it into
//! `~/.fcd/cache/updates/`, answering the workbench's `downloaded` state with
//! the release; an up-to-date build answers `idle` without downloading.
//!
//! ## What it refuses
//!
//! - A newer release with no asset for this platform: the `idle` state carrying
//!   the error text, never a download of the wrong installer.
//! - A failed download: the error text in the state, never a claimed download.

use std::cmp::Ordering;

use serde_json::{Value, json};

use super::Shared::{
	Compare_Version,
	Current_Version,
	Download_Asset,
	Latest_Release,
	Platform_Asset,
};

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
					"type": "idle",
					"updateType": 1,
					"notAvailable": true,
				}));
			}

			let Assets = Release
				.get("assets")
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default();

			let (Name, Url) = match Platform_Asset(&Assets) {
				Some(Found) => Found,

				None => {
					return Ok(json!({
						"type": "idle",
						"updateType": 1,
						"error": format!(
							"release {Tag} has no asset for {} {}",

							std::env::consts::OS,

							std::env::consts::ARCH
						),
					}));
				},
			};

			match Download_Asset(&Name, &Url).await {
				Ok(Path) => {
					Ok(json!({
						"type": "downloaded",
						"update": {
							"version": Tag,
							"productVersion": Tag.trim_start_matches('v'),
							"url": Release.get("url").cloned().unwrap_or(Value::Null),
							"timestamp": Release.get("publishedAt").cloned().unwrap_or(Value::Null),
							"path": Path.to_string_lossy(),
						},
						"explicit": true,
						"overwrite": false,
					}))
				},

				Err(Why) => {
					Ok(json!({
						"type": "idle",
						"updateType": 1,
						"error": Why,
					}))
				},
			}
		},

		Err(Why) => {
			Ok(json!({
				"type": "idle",
				"updateType": 1,
				"error": Why,
			}))
		},
	}
}
