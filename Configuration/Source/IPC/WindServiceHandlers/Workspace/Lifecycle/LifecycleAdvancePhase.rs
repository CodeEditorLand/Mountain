//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::Lifecycle::LifecycleAdvancePhase: advance and reveal
//!
//! ## Contract
//!
//! - `Fn(RunTime, ApplicationHandle, Arguments) -> Result<Value, String>`:
//!   handles wire methods `lifecycle:advancePhase` and `lifecycle:setPhase`;
//!   reads the new phase from `Arguments[0]` (a `u64`, default `1`, truncated
//!   to `u8`), calls `AdvanceAndBroadcast` (which emits
//!   `sky://lifecycle/phaseChanged`), and returns the current phase as JSON.
//!   Under `ReactorLifecycle` the handler awaits `AdvanceAndBroadcast`; the
//!   returned phase is then read from the published snapshot.
//! - `MUST` reveal the hidden-until-ready `main` window at phase `>= 3` when it
//!   is not visible, log the reveal and call `set_focus`; on the dev path
//!   (`LandDevURL` set) any phase `>= 1` reveals it so the live page does not
//!   wait for the workbench to reach Restored.
//! - Refuses nothing: window lookup, visibility, show and focus failures are
//!   logged and swallowed, and the current phase is still returned (mechanism:
//!   `match` arms, never `Err`).
//!
//! ## Limits
//!
//! - A phase value above 255 is truncated by the `as u8` cast; a missing or
//!   non-numeric argument defaults to `1`.
//! - Only the window named `main` is handled; other windows are untouched.
//! - Show and focus errors are logged but not propagated.

/// Advances the lifecycle phase, reveals `main` at phase `>= 3` and returns
/// the current phase.
///
/// # Errors
///
/// Never returns `Err`; the `Result` is the wire-handler signature.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	ApplicationHandle:tauri::AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let NewPhase =
		(Arguments).get(0).and_then(::serde_json::Value::as_u64).unwrap_or(1)

			as u8;

	#[cfg(not(feature = "ReactorLifecycle"))]
	RunTime
		.Environment
		.ApplicationState
		.Feature
		.Lifecycle
		.AdvanceAndBroadcast(NewPhase, &ApplicationHandle);

	#[cfg(feature = "ReactorLifecycle")]
	RunTime
		.Environment
		.ApplicationState
		.Feature
		.Lifecycle
		.AdvanceAndBroadcast(NewPhase, &ApplicationHandle)
		.await;

	if NewPhase >= 3
		|| (!crate::Route::URL::Dev_URL::Fn().is_empty() && NewPhase >= 1)

	{
		match ApplicationHandle.get_webview_window("main") {
			Some(MainWindow) => {
				match MainWindow.is_visible() {
					Ok(false) => {
						match MainWindow.show() {
							Err(Error) => {
								dev_log!(
									"lifecycle",

									"warn: [Lifecycle] main window show() \
									 failed on phase {}: {}",
									NewPhase,

									Error
								);
							},

							Ok(_) => {
								dev_log!(
									"lifecycle",

									"[Lifecycle] main window revealed on \
									 phase {} (hidden-until-ready)",
									NewPhase
								);

								// swallow-policy: justified: main window may
								// already be closing when focus is requested;
								// expected failure
								let _ = MainWindow.set_focus();
							},
						}
					},

					_ => {},
				}
			},

			None => {},
		}
	}

	Ok(json!(RunTime.Environment.ApplicationState.Feature.Lifecycle.GetPhase()))
}

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::Manager;

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
