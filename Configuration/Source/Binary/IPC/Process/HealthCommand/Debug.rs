//! # LibraryMountain::Binary::IPC::Process::HealthCommand::Debug: debug service health probe
//!
//! ## Contract
//!
//! - `cocoon_debug_service_health(app_handle) -> Result<bool, String>`: true
//!   when Vine's `cocoon-main` client is connected, or when the debug state
//!   holds at least one session; false when disconnected and the runtime state
//!   is absent.
//! - Refuses fabricated readiness: a disconnected Cocoon with no sessions, or a
//!   disconnected Cocoon with no runtime state, returns `false` (mechanism:
//!   `match`).
//!
//! ## Limits
//!
//! - Does not probe individual sessions for responsiveness.

/// Reports debug-service readiness: connected Cocoon or at least one debug
/// session.
///
/// # Errors
///
/// Does not currently return `Err`.
#[tauri::command]
pub async fn cocoon_debug_service_health(
	app_handle:tauri::AppHandle,
) -> Result<bool, String> {

	match Vine::Client::Connection::IsClientConnected::Fn("cocoon-main") {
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

use std::sync::Arc;

use tauri::Manager;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
