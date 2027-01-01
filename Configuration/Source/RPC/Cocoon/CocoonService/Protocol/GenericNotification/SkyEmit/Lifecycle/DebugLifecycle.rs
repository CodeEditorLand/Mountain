//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SkyEmit::DebugLifecycle: debug notifications
//!
//! ## Contract
//!
//! - `Fn(<Method>, <Params>, <Environment>)`: strips the `debug.` prefix and
//!   emits `sky://debug/<suffix>` to `main` with `Params` unchanged for the
//!   suffixes `addBreakpoints`, `removeBreakpoints`, `consoleAppend`,
//!   `dap-message`, `breakpointsChanged`, `sessionStart`, `sessionEnd`,
//!   `start`, `stop`, `register`, `stopped` and `session.stopped` (mapped to
//!   `sky://debug/stopped`).
//! - `MUST` log and ignore any other suffix instead of emitting a channel Sky
//!   has no listener for (mechanism: `match` arm `Other`).
//! - `MUST` fan `debug.addBreakpoints` and `debug.removeBreakpoints` back to
//!   `cocoon-main` as `$onDidChangeBreakpoints` with `{added, changed: [],
//!   removed}` so other extensions observe the change (mechanism: spawned
//!   `SendNotificationToSideCar`).
//!
//! ## Limits
//!
//! - Does not await the fan-back; a queued or failed send is invisible here.
//! - Ignores the result of `emit_to`; a failed emit is logged under `sky-emit`
//!   and is not reported to the caller.

/// Forward a `debug.*` notification to its Sky channel.
pub fn Fn(Method: &str, Params: Value, Environment: &MountainEnvironment) {
	let Suffix = Method.strip_prefix("debug.").unwrap_or(Method);

	match Suffix {
		"addBreakpoints" | "removeBreakpoints" | "consoleAppend"
		| "dap-message" | "breakpointsChanged" | "sessionStart"
		| "sessionEnd" | "start" | "stop" | "register" | "stopped" => {
			let EventName = format!("sky://debug/{}", Suffix);

			M!(Environment
			.ApplicationHandle
			.emit_to("main", &EventName, &Params) |> Best_Effort(|Error| crate::dev_log!(
				"sky-emit",

				"[SkyEmit] fail target=main channel={} error={}",

				&EventName,

				Error
			)));
		},

		"session.stopped" => {
			if let Err(Error) = Environment.ApplicationHandle.emit_to(
				"main",
				"sky://debug/stopped",
				&Params,
			) {
				crate::dev_log!(
					"sky-emit",
					"[SkyEmit] fail target=main channel={} error={}",
					"sky://debug/stopped",
					Error
				);
			}
		},

		Other => {
			dev_log!(
				"grpc",
				"warn: [SkyEmit::DebugLifecycle] unknown debug suffix '{}'",
				Other
			);
		},
	}

	if Suffix == "addBreakpoints" || Suffix == "removeBreakpoints" {
		let Added: Vec<Value> = if Suffix == "addBreakpoints" {
			M!(Params |> Key("breakpoints") |> Listed |> Clone |> Default)
		} else {
			Vec::new()
		};

		let Removed: Vec<Value> = if Suffix == "removeBreakpoints" {
			M!(Params |> Key("breakpoints") |> Listed |> Clone |> Default)
		} else {
			Vec::new()
		};

		dev_log!(
			"grpc",
			"[SkyEmit::DebugLifecycle] fan-back debug.{} added={} removed={}",
			Suffix,
			Added.len(),
			Removed.len()
		);

		let Environment = Environment.clone();

		Hosted::Execution::Spawn::Tauri(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				M!(Environment
				.SendNotificationToSideCar(
					"cocoon-main".to_string(),

					"$onDidChangeBreakpoints".to_string(),

					json!({
						"added": Added,
						"changed": [],
						"removed": Removed,
					}),
				)
				.await |> Best_Effort(|Error| crate::dev_log!(
					"ipc",

					"warn: [SkyEmit] Cocoon notification failed: {:?}",

					Error
				)));
			},
		);
	}
}

use Common::IPC::Provider::IPCProviderTrait as _;
use serde_json::{Value, json};
use tauri::Emitter;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
