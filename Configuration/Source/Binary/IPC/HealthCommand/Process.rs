//! # Mountain::Binary::IPC::HealthCommand::Process
//!
//! ## What this is
//!
//! Tauri command `shared_process_service_health`: shared-process service
//! health probe. `storage` is ready when the application state is present and
//! the global memento directory exists; `update` is ready when the update
//! cache directory (or its parent) exists; `search` delegates to
//! `cocoon_search_service_health`.
//!
//! ## What it refuses
//!
//! - Unknown services: return `false`.

use std::sync::Arc;

use tauri::Manager;

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	Binary::IPC::HealthCommand::Search::cocoon_search_service_health,
	IPC::WindServiceHandlers::Update::Shared,
};

#[tauri::command]
pub async fn shared_process_service_health(
	app_handle:tauri::AppHandle,

	service:String,
) -> Result<bool, String> {
	match service.as_str() {
		"storage" => {
			Ok(match app_handle.try_state::<Arc<ApplicationState>>() {
				Some(State) => {
					let Path = State.GlobalMementoPath.lock().clone();

					Path.parent().map(|Parent| Parent.exists()).unwrap_or(false)
				},

				None => false,
			})
		},

		"update" => {
			let Directory = Shared::Cache_Directory();

			Ok(Directory.exists()
				|| Directory
					.parent()
					.map(|Parent| Parent.exists())
					.unwrap_or(false))
		},

		"search" => cocoon_search_service_health(app_handle).await,

		_ => Ok(false),
	}
}
