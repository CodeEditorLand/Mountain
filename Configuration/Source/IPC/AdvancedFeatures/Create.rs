//! # Mountain::IPC::AdvancedFeatures::Create
//!
//! ## What this is
//!
//! Tauri command `mountain_create_collaboration_session`: creates a fresh
//! `CollaborationSession::Struct` with the requested permissions on the
//! `Features` aggregator.
//!
//! ## What it refuses
//!
//! - Missing `Features` state: `"AdvancedFeatures not found in application
//!   state"`.

use tauri::Manager;

use crate::{
	IPC::AdvancedFeatures::{
		CollaborationPermissions::Struct as CollaborationPermissions,
		Features::Struct as Features,
	},
	dev_log,
};

#[tauri::command]
pub async fn mountain_create_collaboration_session(
	app_handle:tauri::AppHandle,

	session_id:String,

	permissions:CollaborationPermissions,
) -> Result<(), String> {
	dev_log!("lifecycle", "Tauri command: create_collaboration_session");

	match app_handle.try_state::<Features>() {
		Some(features) => {
			features.create_collaboration_session(session_id, permissions).await
		},

		None => {
			Err("AdvancedFeatures not found in application state".to_string())
		},
	}
}
