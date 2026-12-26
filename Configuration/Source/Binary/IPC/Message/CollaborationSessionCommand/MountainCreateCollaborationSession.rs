//! # LibraryMountain::Binary::IPC::Message::CollaborationSessionCommand::MountainCreateCollaborationSession: create session
//!
//! ## Contract
//!
//! - `MountainCreateCollaborationSession(app_handle, session_data) ->
//!   Result<Value, String>`: reads string `session_id` from `session_data`,
//!   creates a session with edit/view/comment/share permissions and returns `{
//!   "sessionId": <id> }`.
//!
//! ## Limits
//!
//! - Always grants all four default permissions; custom permission sets are not
//!   accepted from `session_data`.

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

	crate::IPC::AdvancedFeatures::Create::mountain_create_collaboration_session(
		app_handle,

		session_id.clone(),

		crate::IPC::AdvancedFeatures::CollaborationPermissions::Struct {
			can_comment:true,

			can_edit:true,

			can_share:true,

			can_view:true,
		},
	)
	.await?;

	Ok(serde_json::json!({ "sessionId": session_id }))
}

use serde_json::Value;

use tauri::AppHandle;
