//! # Mountain::IPC::AdvancedFeatures::Sessions
//!
//! ## What this is
//!
//! Tauri command `mountain_get_collaboration_sessions`: returns every active
//! `CollaborationSession::Struct` from the `Features` app state.
//!
//! ## What it refuses
//!
//! - Missing `Features` state: returns the error `"AdvancedFeatures not found
//!   in application state"`.

use tauri::Manager;

use crate::{
	IPC::AdvancedFeatures::{
		CollaborationSession::Struct as CollaborationSession,
		Features::Struct as Features,
	},
	dev_log,
};

#[tauri::command]
pub async fn mountain_get_collaboration_sessions(
	app_handle:tauri::AppHandle,
) -> Result<Vec<CollaborationSession>, String> {
	dev_log!("lifecycle", "Tauri command: get_collaboration_sessions");

	match app_handle.try_state::<Features>() {
		Some(features) => Ok(features.get_collaboration_sessions().await),

		None => {
			Err("AdvancedFeatures not found in application state".to_string())
		},
	}
}
