//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SkyEmit::TaskCompleted: finish a task execution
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

/// Remove a finished task execution and tell the renderer.
#[cfg(not(feature = "ReactorTasks"))]
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	Environment
		.ApplicationState
		.Feature
		.Tasks
		.Remove(M!(Params |> Key("id") |> Numbered |> Or(0)));

	let _ = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://task/completed",

		&Params,
	);
}

/// Remove a finished task execution and tell the renderer.
///
/// # Reactor mode
///
/// Under `ReactorTasks` this is an `async fn`: it awaits the typed task
/// registry `Remove` command before emitting `sky://task/completed`.
#[cfg(feature = "ReactorTasks")]
pub async fn Fn(Params:Value, Environment:&MountainEnvironment) {

	Environment
		.ApplicationState
		.Feature
		.Tasks
		.Remove(M!(Params |> Key("id") |> Numbered |> Or(0)))
		.await;

	let _ = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://task/completed",

		&Params,
	);
}

use serde_json::Value;

use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;
