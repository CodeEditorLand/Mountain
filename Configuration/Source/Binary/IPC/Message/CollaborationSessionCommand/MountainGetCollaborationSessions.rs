//! # LibraryMountain::Binary::IPC::Message::CollaborationSessionCommand::MountainGetCollaborationSessions: list sessions
//!
//! ## Contract
//!
//! - `MountainGetCollaborationSessions(app_handle) -> Result<Value, String>`:
//!   serialises the existing session list.
//!
//! ## Limits
//!
//! - Serialisation failures return error strings.

/// Returns the existing collaboration sessions serialised as JSON.
///
/// # Errors
///
/// Returns an error if serialisation fails.
#[tauri::command]
pub async fn MountainGetCollaborationSessions(
	app_handle:AppHandle,
) -> Result<Value, String> {

	let sessions =
		crate::IPC::AdvancedFeatures::Sessions::mountain_get_collaboration_sessions(
			app_handle,
		)
		.await;

	M!(serde_json::to_value(&sessions)
		|> Context("Failed to serialize collaboration sessions"))
}

use serde_json::Value;

use tauri::AppHandle;
