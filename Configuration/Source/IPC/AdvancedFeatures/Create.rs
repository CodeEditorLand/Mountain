//! # LibraryMountain::IPC::AdvancedFeatures::Create: collaboration session command
//!
//! ## Contract
//!
//! - `mountain_create_collaboration_session(<AppHandle>, <SessionID>,
//!   <Permissions>) -> Result<(), String>`: creates a fresh
//!   `CollaborationSession::AdvancedFeaturesCollaborationSession` with the
//!   requested permissions on the `Features` aggregator.
//! - Refuses a missing `Features` state with the error `"AdvancedFeatures not
//!   found in application state"` (mechanism: `match` on `try_state`).
//!
//! ## Limits
//!
//! - An existing session under the same id is replaced; an insert failure
//!   (allocator out of pages) is discarded and the command still returns
//!   `Ok(())`.
//!
//! External contract: the `#[tauri::command]` function name is the wire method
//! name.

/// Create a collaboration session under `session_id` with the given
/// permissions.
#[tauri::command]
pub async fn mountain_create_collaboration_session(
	app_handle: tauri::AppHandle,

	session_id: String,

	permissions: CollaborationPermissions,
) -> Result<(), String> {
	dev_log!("lifecycle", "Tauri command: create_collaboration_session");

	match app_handle.try_state::<Features>() {
		Some(features) => {
			features.CreateCollaborationSession(session_id, permissions).await
		},

		None => {
			Err("AdvancedFeatures not found in application state".to_string())
		},
	}
}

use tauri::Manager;

use crate::{
	IPC::AdvancedFeatures::{
		CollaborationPermissions::AdvancedFeaturesCollaborationPermissions as CollaborationPermissions,
		Features::AdvancedFeaturesFeatures as Features,
	},
	dev_log,
};
