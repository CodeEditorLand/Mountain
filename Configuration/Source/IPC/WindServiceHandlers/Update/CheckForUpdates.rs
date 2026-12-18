//! # Mountain::IPC::WindServiceHandlers::Update::CheckForUpdates
//!
//! ## What this is
//!
//! Wire method `update:checkForUpdates`: reads the newest release from the
//! product's release feed and answers the workbench update state - the
//! `available for download` state with the release when its tag sorts above
//! the running version, else `idle` with `notAvailable` (or `error` when the
//! feed could not be read).
//!
//! ## What it refuses
//!
//! - An unreachable feed: an `idle` state carrying the error text, never a
//!   claim that the build is up to date.

use std::cmp::Ordering;

use serde_json::{Value, json};

use super::Shared::{Compare_Version, Current_Version, Latest_Release};

pub async fn Fn() -> Result<Value, String> {
	let Current = Current_Version();

	match Latest_Release().await {
		Ok(Release) => {
			let Tag = Release
				.get("tag")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			match Compare_Version(&Tag, &Current) {
				Ordering::Greater => {
					Ok(json!({
						"type": "available for download",
						"update": {
							"version": Tag,
							"productVersion": Tag.trim_start_matches('v'),
							"url": Release.get("url").cloned().unwrap_or(Value::Null),
							"timestamp": Release.get("publishedAt").cloned().unwrap_or(Value::Null),
						},
						"canInstall": true,
					}))
				},

				_ => {
					Ok(json!({
						"type": "idle",
						"updateType": 1,
						"notAvailable": true,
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
