//! # LibraryMountain::RPC::CocoonService::GenericNotification::SkyEmit::DebugLifecycle: debug notifications
//!
//! ## Contract
//!
//! - `Fn(<Method>, <Params>, <Environment>)`: strips the `debug.` prefix and
//!   emits `sky://debug/<suffix>` to `main` with `Params` unchanged for the
//!   suffixes `addBreakpoints`, `removeBreakpoints`, `consoleAppend`,
//!   `dap-message`, `breakpointsChanged`, `sessionStart`, `sessionEnd`,
//!   `start`, `stop`, `register`, `stopped` and `session.stopped` (mapped to
//!   `sky://debug/stopped`).
//! - `MUST` log and ignore any other suffix instead of emitting a channel
//!   Sky has no listener for (mechanism: `match` arm `Other`).
//!
//! ## Limits
//!
//! - Does not fan breakpoint changes back to other extensions; that
//!   fan-back lives in `Vine::Server::Notification::DebugLifecycle`.
//! - Ignores the result of `emit_to`; a failed emit is not reported.

use serde_json::Value;
use tauri::Emitter;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

/// Forward a `debug.*` notification to its Sky channel.
pub fn Fn(Method:&str, Params:Value, Environment:&MountainEnvironment) {
	let Suffix = Method.strip_prefix("debug.").unwrap_or(Method);

	match Suffix {
		"addBreakpoints" | "removeBreakpoints" | "consoleAppend"
		| "dap-message" | "breakpointsChanged" | "sessionStart"
		| "sessionEnd" | "start" | "stop" | "register" | "stopped" => {
			let EventName = format!("sky://debug/{}", Suffix);

			let _ = Environment.ApplicationHandle.emit_to(
				"main",
				&EventName,
				&Params,
			);
		},

		"session.stopped" => {
			let _ = Environment.ApplicationHandle.emit_to(
				"main",
				"sky://debug/stopped",
				&Params,
			);
		},

		Other => {
			dev_log!(
				"grpc",
				"warn: [SkyEmit::DebugLifecycle] unknown debug suffix '{}'",
				Other
			);
		},
	}
}
