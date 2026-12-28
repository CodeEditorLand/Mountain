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
//! - Ignores the result of `emit_to`; a failed emit is logged under `sky-emit`
//!   and is not reported to the caller.

/// Show a transient status-bar message through `sky://statusbar/set-message`.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let Text = M!(Params |> Key("text") |> Texted |> Or("") |> Genic);

	let Text = match Text.is_empty() {
		true => M!(Params |> Key("message") |> Texted |> Or("") |> Genic),

		false => Text,
	};

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://statusbar/set-message",

		json!({ "hideAfter": M!(Params |> Key("hideAfter") |> Numbered), "text": Text }),
	) {
		crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://statusbar/set-message",

			Error
		);
	}
}

use serde_json::{Value, json};

use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;
