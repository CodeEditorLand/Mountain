//! # Mountain::IPC::WindServiceHandlers::Lifecycle::LifecycleAdvancePhase
//!
//! ## What this is
//!
//! Wire method `lifecycle:advancePhase` / `lifecycle:setPhase`: advances the
//! lifecycle phase (Starting → Ready → Restored → Eventually) and broadcasts
//! `sky://lifecycle/phaseChanged`; at phase ≥ 3 reveals the hidden-until-ready
//! main window, logs the reveal and calls `set_focus()`.
//!
//! ## What it refuses
//!
//! - Nothing locally: window show/focus failures are logged and swallowed;
//!   returns the current phase.

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::Manager;

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	ApplicationHandle:tauri::AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let NewPhase =
		(Arguments).get(0).and_then(::serde_json::Value::as_u64).unwrap_or(1)
			as u8;

	RunTime
		.Environment
		.ApplicationState
		.Feature
		.Lifecycle
		.AdvanceAndBroadcast(NewPhase, &ApplicationHandle);

	if NewPhase >= 3 {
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
