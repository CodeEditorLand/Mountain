//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::IsLatestVersion: version check
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: handles wire method
//!   `update:isLatestVersion`; compares the newest release `tag` with
//!   `Current_Version` and returns `true` when the tag sorts `Less` or `Equal`.
//! - Refuses an unreachable feed as `false`: logs the failure with `dev_log!`
//!   and returns `false`, never `true` (mechanism: `match` on `Result`).
//!
//! ## Limits
//!
//! - Always returns `Ok`; the failure is only logged.
//! - A release body without `tag` compares as the empty tag.

/// Returns whether the running version is at least the newest release tag.
pub async fn Fn() -> Result<Value, String> {

	match Latest_Release().await {
		Ok(Release) => {
			Ok(json!(matches!(
				Compare_Version(
					Release.get("tag").and_then(Value::as_str).unwrap_or(""),

					&Current_Version()
				),

				Ordering::Less | Ordering::Equal
			)))
		},

		Err(Why) => {
			dev_log!("update", "update:isLatestVersion failed: {}", Why);

			Ok(json!(false))
		},
	}
}

use std::cmp::Ordering;

use serde_json::{Value, json};

use super::Shared::{
	Contract::Current_Version::Fn as Current_Version,
	Version::{
		Compare_Version::Fn as Compare_Version,
		Latest_Release::Fn as Latest_Release,
	},
};

use crate::dev_log;
