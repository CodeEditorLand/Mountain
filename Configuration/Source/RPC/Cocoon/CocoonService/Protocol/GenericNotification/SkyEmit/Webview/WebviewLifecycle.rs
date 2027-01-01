//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SkyEmit::WebviewLifecycle: webview lifecycle notifications
//!
//! ## Contract
//!
//! - `Fn(<Method>, <Params>, <Environment>)`: strips the `webview.` prefix,
//!   maps `setHtml` to `set-html` and `show` to `reveal`, and emits
//!   `sky://webview/<suffix>` to `main` with `Params` unchanged for the
//!   suffixes `setTitle`, `setIconPath`, `setHtml`, `setOptions`, `updateView`,
//!   `reveal`, `show`, `create`, `registerView`, `unregisterView`,
//!   `registerCustomEditor`, `unregisterCustomEditor` and `ready`.
//! - `MUST` log and ignore any other suffix instead of emitting a channel Sky
//!   has no listener for (mechanism: `match` arm `Other`).
//!
//! ## Limits
//!
//! - Does not canonicalise positional `[handle, value]` arrays; the Sky bridge
//!   reads named keys, and the request path reshapes arrays in
//!   `Track/Effect/CreateEffectForRequest/Webview/CreateEffect.rs`.
//! - Ignores the result of `emit_to`; a failed emit is logged under `sky-emit`
//!   and is not reported to the caller.

/// Forward a `webview.*` lifecycle notification to its Sky channel.
pub fn Fn(Method: &str, Params: Value, Environment: &MountainEnvironment) {
	let Suffix = Method.strip_prefix("webview.").unwrap_or(Method);

	let EventName = format!(
		"sky://webview/{}",
		(match Suffix {
			"setTitle"
			| "setIconPath"
			| "setOptions"
			| "updateView"
			| "reveal"
			| "create"
			| "registerView"
			| "unregisterView"
			| "registerCustomEditor"
			| "unregisterCustomEditor"
			| "ready" => Suffix,

			"setHtml" => "set-html",

			"show" => "reveal",

			Other => {
				Hosted::Diagnostic_Log!(
					Hosted::Diagnostic::Code::MountainWebviewUnknownSuffix,

					"[SkyEmit::WebviewLifecycle] unknown webview suffix '{}'",

					Other;
					"method" => Method,

					"suffix" => Other
				);

				return;
			},
		})
	);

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
