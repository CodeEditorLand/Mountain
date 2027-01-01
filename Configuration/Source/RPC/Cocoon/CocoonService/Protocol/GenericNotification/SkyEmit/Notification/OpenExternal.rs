//! # SkyEmit::Notification::OpenExternal: open a URL in the system browser
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: emits `sky://native/openExternal` with `{
//!   url }`.
//! - A missing or non-string `url` becomes `""` (mechanism: `Or`).
//!
//! ## Limits
//!
//! - Does not open the URL itself; the renderer hands it to the platform.
//! - The emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the outcome
//!   and counts it with a bounded failed-emit gap under `ReactorBestEffort`;
//!   the emit result is not returned to the caller.
//!
//! Because: the renderer owns the platform hand-off rather than the extension
//! shelling out.

/// Ask the renderer to open `url` in the system browser.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Environment.ApplicationHandle,

		"sky://native/openExternal",

		json!({ "url": M!(Params |> Key("url") |> Texted |> Or("") |> Genic) }),
	);
}

use serde_json::{Value, json};

use crate::Environment::MountainEnvironment::MountainEnvironment;
