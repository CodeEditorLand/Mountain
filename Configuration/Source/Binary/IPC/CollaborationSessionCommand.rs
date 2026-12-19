//! # Mountain::Binary::IPC::CollaborationSessionCommand: collaboration session commands
//!
//! ## Contract
//!
//! - `MountainCreateCollaborationSession(app_handle, session_data) ->
//!   Result<Value, String>`: reads string `session_id` from `session_data`,
//!   creates a session with edit/view/comment/share permissions and returns `{
//!   "sessionId": <id> }`.
//! - `MountainGetCollaborationSessions(app_handle) -> Result<Value, String>`:
//!   serialises the existing session list.
//! - Refuses a missing or non-string `session_id` with `"Missing or invalid
//!   session_id in session_data"` (mechanism: `Require`); creation and
//!   serialisation failures return error strings (mechanism: `Result`, `M!`).
//!
//! ## Limits
//!
//! - Always grants all four default permissions; custom permission sets are not
//!   accepted from `session_data`.

use serde_json::Value;
use tauri::AppHandle;

/// Creates a collaboration session with full default permissions and returns
/// `{ "sessionId": <id> }`.
///
/// # Errors
///
/// Returns an error if `session_id` is missing or not a string, or if session
/// creation fails.
#[tauri::command]
pub async fn MountainCreateCollaborationSession(
	app_handle:AppHandle,

	session_data:Value,
) -> Result<Value, String> {
	// Extract session_id and permissions from the JSON object
	let session_id = M!(session_data
		|> Key("session_id")
		|> Texted
		|> Require("Missing or invalid session_id in session_data"))?
	.to_string();

	// For now, use default permissions
	let permissions =
		crate::IPC::AdvancedFeatures::CollaborationPermissions::Struct {
			can_comment:true,

			can_edit:true,

			can_share:true,

			can_view:true,
		};

	crate::IPC::AdvancedFeatures::Create::mountain_create_collaboration_session(
		app_handle,

		session_id.clone(),

		permissions,
	)
	.await?;

	Ok(serde_json::json!({ "sessionId": session_id }))
}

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
