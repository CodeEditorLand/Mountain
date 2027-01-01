//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SkyEmit::StatusBarMessage: transient status-bar message
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: reads `text` (falling back to `message`,
//!   then `""`) and `hideAfter` (number or null) and emits
//!   `sky://statusbar/set-message` to `main` with `{ text, hideAfter }`.
//! - `MUST` default a missing `text` to `""` and `hideAfter` to `null`
//!   (mechanism: `Or`/`Numbered`).
//!
//! ## Limits
//!
//! - Does not validate the text or the hide delay.
//! - Routes through `IPC::SkyEmit::LogSkyEmit` (main-targeted, logged and
//!   accounted); a failed emit is logged under `sky-emit` and is not reported
//!   to the caller.

/// Show a transient status-bar message through `sky://statusbar/set-message`.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let Text = M!(Params |> Key("text") |> Texted |> Or("") |> Genic);

	let Text = match Text.is_empty() {
		true => M!(Params |> Key("message") |> Texted |> Or("") |> Genic),

		false => Text,
	};

	// swallow-policy: justified: best-effort status-bar telemetry emit; failure
	// must not affect the caller
	let _ = LogSkyEmit(
		&Environment.ApplicationHandle,

		"sky://statusbar/set-message",

		json!({ "hideAfter": M!(Params |> Key("hideAfter") |> Numbered), "text": Text }),
	);
}

use serde_json::{Value, json};

use crate::{
	Environment::MountainEnvironment::MountainEnvironment,
	IPC::SkyEmit::LogSkyEmit,
};
