//! # LibraryMountain::RPC::CocoonService::GenericNotification::SkyEmit::TaskCompleted: finish a task execution
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: reads `id` (default `0`), removes that
//!   execution from `ApplicationState.Feature.Tasks`, then emits
//!   `sky://task/completed` to `main` with `Params` unchanged.
//! - `MUST` remove the active execution before emitting (mechanism: sequential
//!   `Remove` then `emit_to`).
//!
//! ## Limits
//!
//! - Does not validate the task id; a missing id becomes `0` and removes
//!   nothing.
//! - Ignores the result of `emit_to`; a failed emit is not reported.

use serde_json::Value;
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Remove a finished task execution and tell the renderer.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let TaskID = M!(Params |> Key("id") |> Numbered |> Or(0));

	Environment
		.ApplicationState
		.Feature
		.Tasks
		.Remove(TaskID);

	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		"sky://task/completed",
		&Params,
	);
}
