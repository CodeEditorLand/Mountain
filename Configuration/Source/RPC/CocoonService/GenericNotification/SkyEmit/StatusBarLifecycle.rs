//! # LibraryMountain::RPC::CocoonService::GenericNotification::SkyEmit::StatusBarLifecycle: status-bar update/dispose
//!
//! ## Contract
//!
//! - `Fn(<Method>, <Params>, <Environment>)`: strips the `statusBar.` prefix
//!   and emits `sky://statusbar/<channel>` to `main` with `Params` unchanged
//!   except that a missing `id` is filled from `itemId`, `handle` or `entryId`.
//!   Known suffixes: `update`, `create`, `dispose`, `disposeEntry`/
//!   `dispose-entry`, `setEntry`/`set-entry`, `setMessage`/`set-message` and
//!   `disposeMessage`/`dispose-message` (camelCase maps to the kebab channel).
//! - `MUST` keep the canonical `sky://statusbar/` prefix (no hyphen).
//!
//! ## Limits
//!
//! - Logs and ignores an unknown suffix instead of emitting a channel Sky has
//!   no listener for (mechanism: `match` arm `Other`).
//! - Ignores the result of `emit_to`; a failed emit is not reported.

use serde_json::Value;
use tauri::Emitter;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

/// Emit `sky://statusbar/<suffix>` for `statusBar.update`/`statusBar.dispose`.
pub fn Fn(
	Method:&str,
	mut Params:Value,
	Environment:&MountainEnvironment,
) {
	let Suffix = Method.strip_prefix("statusBar.").unwrap_or(Method);

	let ChannelSuffix = match Suffix {
		"update" => "update",

		"create" => "create",

		"dispose" => "dispose",

		"disposeEntry" | "dispose-entry" => "dispose-entry",

		"setEntry" | "set-entry" => "set-entry",

		"setMessage" | "set-message" => "set-message",

		"disposeMessage" | "dispose-message" => "dispose-message",

		Other => {
			dev_log!(
				"grpc",
				"warn: [SkyEmit::StatusBarLifecycle] unknown statusBar suffix \
				 '{}'",
				Other
			);

			return;
		},
	};

	if let Value::Object(Object) = &mut Params {
		if !Object.contains_key("id") {
			let Fallback = Object
				.get("itemId")
				.or_else(|| Object.get("handle"))
				.or_else(|| Object.get("entryId"))
				.cloned();

			if let Some(ID) = Fallback {
				Object.insert("id".to_string(), ID);
			}
		}
	}

	let EventName = format!("sky://statusbar/{}", ChannelSuffix);

	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		&EventName,
		&Params,
	);
}
