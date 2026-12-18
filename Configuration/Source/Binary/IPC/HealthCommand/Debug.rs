//! # Mountain::Binary::IPC::HealthCommand::Debug
//!
//! ## What this is
//!
//! Tauri command `cocoon_debug_service_health`: debug-adapter-protocol
//! service health probe. Ready when Cocoon's `cocoon-main` sidecar is
//! connected or the debug state holds at least one active session.
//!
//! ## What it refuses
//!
//! - No fabricated readiness: a disconnected Cocoon with no active session
//!   answers `false`.

use std::sync::Arc;

use tauri::Manager;

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

#[tauri::command]
pub async fn cocoon_debug_service_health(
	app_handle:tauri::AppHandle,
) -> Result<bool, String> {
	let Connected = ::Vine::Client::IsClientConnected::Fn("cocoon-main");

	match Connected {
		true => Ok(true),

		false => {
			match app_handle.try_state::<Arc<ApplicationRunTime>>() {
				Some(RunTime) => {
					let Sessions = RunTime
						.Environment
						.ApplicationState
						.Feature
						.Debug
						.GetAllDebugSessions();

					Ok(!Sessions.is_empty())
				},

				None => Ok(false),
			}
		},
	}
}
