//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::CheckForUpdates: update state
//!
//! ## Contract
//!
//! - `Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String>`: handles
//!   wire method `update:checkForUpdates`.
//! - With `AirIntegration` compiled and a healthy Air updates daemon attached
//!   to the runtime environment, asks the daemon's configured update server
//!   through the Air `CheckForUpdates` RPC: an offered update answers `{
//!   canInstall: true, type: "available for download", update: {
//!   productVersion, timestamp: null, url, version } }`; no offer answers `{
//!   notAvailable: true, type: "idle", updateType: 1 }`; a daemon error answers
//!   `{ error: <why>, type: "idle", updateType: 1 }`. An Air check RPC failure
//!   falls back to the native GitHub release feed.
//! - Native path: reads `Latest_Release` and compares its `tag` with
//!   `Current_Version`.
//! - `MUST` answer `{ canInstall: true, type: "available for download", update:
//!   { productVersion, timestamp, url, version } }` only when the tag sorts
//!   `Greater` than the running version (mechanism: `Compare_Version`
//!   + `match`).
//! - Otherwise answers `{ notAvailable: true, type: "idle", updateType: 1 }`.
//! - Refuses a failed feed read without claiming up-to-date: returns `{ error:
//!   <why>, type: "idle", updateType: 1 }` (mechanism: `match` on `Result`).
//!
//! ## Limits
//!
//! - Always returns `Ok`; a feed failure is carried in the payload's `error`
//!   field, not as `Err`.
//! - `productVersion` strips leading `v` characters from the tag; a release
//!   body without `tag` compares as the empty tag.
//! - The Air path uses the daemon's `stable` channel and reports `timestamp:
//!   null` because the RPC carries no publication timestamp.

/// Returns the workbench update state for the running version, emitting one
/// `update:check` OTel span around the work.
///
/// Never returns `Err`; a feed failure is reported in the `error` field.
pub async fn Fn(RunTime: Arc<ApplicationRunTime>) -> Result<Value, String> {
	#[cfg(feature = "Telemetry")]
	let Started = crate::Diagnostics::NowNano::Fn();

	let Result = Run(RunTime).await;

	crate::otel_span!(
		Common::Generated::TelemetrySchema::Event::UpdateCheck.ID(),
		Started,
		&[(
			Common::Generated::TelemetrySchema::OTelAttributes::UpdateStage,
			"check"
		)]
	);

	Result
}

async fn Run(RunTime: Arc<ApplicationRunTime>) -> Result<Value, String> {
	#[cfg(feature = "AirIntegration")]
	{
		if let Some(mut Client) = super::Shared::Air::Client(&RunTime).await {
			match super::Shared::Air::Check(&mut Client, &Current_Version())
				.await
			{
				Ok(Answer) if !Answer.Error.is_empty() => {
					return Ok(json!({
						"error": Answer.Error,
						"type": "idle",
						"updateType": 1,
					}));
				},

				Ok(Answer) if Answer.Available => {
					return Ok(json!({
						"canInstall": true,
						"type": "available for download",
						"update": {
							"productVersion": Answer.Version.trim_start_matches('v'),
							"timestamp": Value::Null,
							"url": Answer.DownloadURL,
							"version": Answer.Version,
						},
					}));
				},

				Ok(_) => {
					return Ok(json!({
						"notAvailable": true,
						"type": "idle",
						"updateType": 1,
					}));
				},

				Err(Why) => {
					dev_log!(
						"update",
						"update: Air check failed, using native feed: {}",
						Why
					);
				},
			}
		}
	}

	#[cfg(not(feature = "AirIntegration"))]
	let _ = &RunTime;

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
						"canInstall": true,
						"type": "available for download",
						"update": {
							"productVersion": Tag.trim_start_matches('v'),
							"timestamp": Release.get("publishedAt").cloned().unwrap_or(Value::Null),
							"url": Release.get("url").cloned().unwrap_or(Value::Null),
							"version": Tag,
						},
					}))
				},

				_ => {
					Ok(json!({
						"notAvailable": true,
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
