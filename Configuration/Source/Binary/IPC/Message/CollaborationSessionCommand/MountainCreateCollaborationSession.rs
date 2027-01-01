//! # LibraryMountain::Binary::IPC::Message::CollaborationSessionCommand::MountainCreateCollaborationSession: create session
//!
//! ## Contract
//!
//! - `MountainCreateCollaborationSession(app_handle, session_data) ->
//!   Result<Value, String>`: reads string `session_id` from `session_data`,
//!   reads the optional `permissions` object (`can_edit`/`canEdit`,
//!   `can_view`/`canView`, `can_comment`/`canComment`, `can_share`/`canShare`;
//!   each boolean flag defaults to `true` when the object or flag is absent or
//!   not a bool), creates a session with those permissions and returns `{
//!   "sessionId": <id> }`.
//!
//! ## Limits
//!
//! - A non-object `permissions` value is ignored and all four flags default to
//!   `true`; unknown permission keys are ignored.

/// Creates a collaboration session with the requested (or default) permissions
/// and returns `{ "sessionId": <id> }`.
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

	let Permissions = match session_data.get("permissions") {
		Some(Value::Object(Object)) => {
			let Flag = |Snake:&str, Camel:&str| -> bool {
				Object
					.get(Snake)
					.or_else(|| Object.get(Camel))
					.and_then(Value::as_bool)
					.unwrap_or(true)
			};

			crate::IPC::AdvancedFeatures::CollaborationPermissions::AdvancedFeaturesCollaborationPermissions {
				can_comment:Flag("can_comment", "canComment"),

				can_edit:Flag("can_edit", "canEdit"),

				can_share:Flag("can_share", "canShare"),

				can_view:Flag("can_view", "canView"),
			}
		},

		_ => {
			crate::IPC::AdvancedFeatures::CollaborationPermissions::AdvancedFeaturesCollaborationPermissions {
				can_comment:true,

				can_edit:true,

				can_share:true,

				can_view:true,
			}
		},
	};

	crate::IPC::AdvancedFeatures::Create::mountain_create_collaboration_session(
		app_handle,

		session_id.clone(),

		Permissions,
	)
	.await?;

	Ok(serde_json::json!({ "sessionId": session_id }))
}

use serde_json::Value;

use tauri::AppHandle;
