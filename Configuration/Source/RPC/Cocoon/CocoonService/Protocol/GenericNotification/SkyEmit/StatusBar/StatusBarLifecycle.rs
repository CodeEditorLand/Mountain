//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SkyEmit::StatusBarLifecycle: status-bar update/dispose
//!
//! ## Contract
//!
//! - `Fn(<Method>, <Params>, <Environment>)`: strips the `statusBar.` prefix
//!   and emits `sky://statusbar/<channel>` to `main` with `Params` unchanged
//!   except that a missing `id` is filled from `itemId`, `handle` or `entryID`.
//!   Known suffixes: `update`, `create`, `dispose`, `disposeEntry`/
//!   `dispose-entry`, `setEntry`/`set-entry`, `setMessage`/`set-message` and
//!   `disposeMessage`/`dispose-message` (camelCase maps to the kebab channel).
//! - `MUST` keep the canonical `sky://statusbar/` prefix (no hyphen).
//!
//! ## Limits
//!
//! - Logs and ignores an unknown suffix instead of emitting a channel Sky has
//!   no listener for (mechanism: `match` arm `Other`).
//! - Ignores the result of `emit_to`; a failed emit is logged under `sky-emit`
//!   and is not reported to the caller.

/// Emit `sky://statusbar/<suffix>` for `statusBar.update`/`statusBar.dispose`.
pub fn Fn(Method:&str, mut Params:Value, Environment:&MountainEnvironment) {

	let ChannelSuffix =
		match Method.strip_prefix("statusBar.").unwrap_or(Method) {
			"update" => "update",

			"create" => "create",

			"dispose" => "dispose",

			"disposeEntry" | "dispose-entry" => "dispose-entry",

			"setEntry" | "set-entry" => "set-entry",

			"setMessage" | "set-message" => "set-message",

			"disposeMessage" | "dispose-message" => "dispose-message",

			Other => {
				Hosted::Diagnostic_Log!(
					Hosted::Diagnostic::Code::MountainStatusBarUnknownSuffix,

					"[SkyEmit::StatusBarLifecycle] unknown statusBar suffix '{}'",

					Other;
					"method" => Method,

					"suffix" => Other
				);

				return;
			},
		};

	if let Value::Object(Object) = &mut Params {
		if !Object.contains_key("id") {
			let Fallback = Object
				.get("itemId")
				.or_else(|| Object.get("handle"))
				.or_else(|| Object.get("entryID"))
				.cloned();

			if let Some(ID) = Fallback {
				Object.insert("id".to_string(), ID);
			}
		}
	}

	let EventName = format!("sky://statusbar/{}", ChannelSuffix);

	M!(Environment.ApplicationHandle.emit_to("main", &EventName, &Params) |> Best_Effort(|Error| Hosted::Diagnostic_Log!(
		Hosted::Diagnostic::Code::MountainSkyEmitDeliveryFailed,

		"[SkyEmit] fail target=main channel={} error={}",

		&EventName,

		Error;

		"channel" => &EventName,

		"error" => Error,

		"target" => "main"
	)));
}

use serde_json::Value;

use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;
