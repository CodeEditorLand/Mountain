//! # LibraryMountain::IPC::AdvancedFeatures::Sessions: collaboration sessions command
//!
//! ## Contract
//!
//! - `mountain_get_collaboration_sessions(<AppHandle>) -> Result<Vec<
//!   CollaborationSession>, String>`: returns a clone of every collaboration
//!   session held by the `Features` app state.
//! - Refuses a missing `Features` state with the error `"AdvancedFeatures not
//!   found in application state"` (mechanism: `match` on `try_state`).
//!
//! ## Limits
//!
//! - Returns all sessions in the map, including ones past their idle timeout
//!   until the monitor prunes them.
//!
//! External contract: the `#[tauri::command]` function name is the wire method
//! name.

/// Return every collaboration session from the managed `Features` state.
#[tauri::command]
pub async fn mountain_get_collaboration_sessions(
	app_handle:tauri::AppHandle,
) -> Result<Vec<CollaborationSession>, String> {

	dev_log!("lifecycle", "Tauri command: get_collaboration_sessions");

	match app_handle.try_state::<Features>() {
		Some(features) => Ok(features.GetCollaborationSessions().await),

		None => {
			Err("AdvancedFeatures not found in application state".to_string())
		},
	}
}

use tauri::Manager;

use crate::{
	IPC::AdvancedFeatures::{
		CollaborationSession::AdvancedFeaturesCollaborationSession as CollaborationSession,
		Features::AdvancedFeaturesFeatures as Features,
	},
	dev_log,
};
