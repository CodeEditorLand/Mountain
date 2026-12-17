//! # Mountain::Binary::IPC::CollaborationSessionCommand
//!
//! ## What this is
//!
//! Tauri commands for collaboration sessions:
//! `MountainCreateCollaborationSession` extracts `session_id`, applies default
//! permissions (edit/view/comment/share) and returns `{sessionId}`;
//! `MountainGetCollaborationSessions` serialises the session list.
//!
//! ## What it refuses
//!
//! - Missing/invalid `session_id` or serialisation failures: error strings.

use serde_json::Value;
use tauri::AppHandle;

/// Create collaboration session.
///
/// Creates a new collaboration session for multi-user editing.
///
/// # Arguments
///
/// * `app_handle` - Tauri application handle
/// * `session_data` - JSON object containing session configuration
///
/// # Returns
///
/// Returns `{ "sessionId": <id> }` for the created session, or an error
/// string.
///
/// # Errors
///
/// Returns an error if:
/// - Session data is invalid
/// - Session creation fails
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
			can_edit:true,

			can_view:true,

			can_comment:true,

			can_share:true,
		};

	crate::IPC::AdvancedFeatures::Create::mountain_create_collaboration_session(
		app_handle,

		session_id.clone(),

		permissions,
	)
	.await?;

	Ok(serde_json::json!({ "sessionId": session_id }))
}

/// Get collaboration sessions.
///
/// Retrieves existing collaboration sessions.
///
/// # Arguments
///
/// * `app_handle` - Tauri application handle
///
/// # Returns
///
/// Returns sessions JSON, or an error string.
///
/// # Errors
///
/// Returns an error if sessions cannot be retrieved.
#[tauri::command]
pub async fn MountainGetCollaborationSessions(
	app_handle:AppHandle,
) -> Result<Value, String> {
	let sessions =
		crate::IPC::AdvancedFeatures::Sessions::mountain_get_collaboration_sessions(
			app_handle,
		)
		.await;

	serde_json::to_value(&sessions).map_err(|e| {
		format!("Failed to serialize collaboration sessions: {}", e)
	})
}
