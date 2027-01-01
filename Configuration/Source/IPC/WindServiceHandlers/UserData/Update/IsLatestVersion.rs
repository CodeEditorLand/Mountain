//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::IsLatestVersion: version check
//!
//! ## Contract
//!
//! - `Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String>`: handles
//!   wire method `update:isLatestVersion`.
//! - With `AirIntegration` compiled and a healthy Air updates daemon attached
//!   to the runtime environment, compares the daemon-offered version with
//!   `Current_Version`: no offer answers `true`, an offer answers `true` when
//!   its version sorts `Less` or `Equal` and `false` when `Greater`, and a
//!   daemon error is logged and answers `false`. An Air check RPC failure falls
//!   back to the native GitHub release feed.
//! - Native path: compares the newest release `tag` with `Current_Version` and
//!   returns `true` when the tag sorts `Less` or `Equal`.
//! - Refuses an unreachable feed as `false`: logs the failure with `dev_log!`
//!   and returns `false`, never `true` (mechanism: `match` on `Result`).
//!
//! ## Limits
//!
//! - Always returns `Ok`; the failure is only logged.
//! - A release body without `tag` compares as the empty tag.

/// Returns whether the running version is at least the newest release tag.
pub async fn Fn(RunTime: Arc<ApplicationRunTime>) -> Result<Value, String> {
	#[cfg(feature = "AirIntegration")]
	{
		if let Some(mut Client) = super::Shared::Air::Client(&RunTime).await {
			match super::Shared::Air::Check(&mut Client, &Current_Version())
				.await
			{
				Ok(Answer) if !Answer.Error.is_empty() => {
					dev_log!(
						"update",
						"update:isLatestVersion Air error: {}",
						Answer.Error
					);

					return Ok(json!(false));
				},

				Ok(Answer) if Answer.Available => {
					return Ok(json!(matches!(
						Compare_Version(&Answer.Version, &Current_Version()),
						Ordering::Less | Ordering::Equal
					)));
				},

				Ok(_) => return Ok(json!(true)),

				Err(Why) => {
					dev_log!(
						"update",
						"update:isLatestVersion Air check failed, using native feed: {}",
						Why
					);
				},
			}
		}
	}

	#[cfg(not(feature = "AirIntegration"))]
	let _ = &RunTime;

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

use std::{cmp::Ordering, sync::Arc};

use serde_json::{Value, json};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
use super::Shared::{
	Contract::Current_Version::Fn as Current_Version,
	Version::{
		Compare_Version::Fn as Compare_Version,
		Latest_Release::Fn as Latest_Release,
	},
};
