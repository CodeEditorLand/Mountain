//! # LibraryMountain::Binary::IPC::Process::HealthCommand::Process: shared-process health probe
//!
//! ## Contract
//!
//! - `shared_process_service_health(app_handle, service) -> Result<bool,
//!   String>`: dispatches `storage`, `update` and `search`; `storage` is ready
//!   when the application state is present and the parent of
//!   `GlobalMementoPath` exists; `update` is ready when the update cache
//!   directory or its parent exists; `search` delegates to
//!   `cocoon_search_service_health`.
//! - Refuses unknown service names by returning `false` (mechanism: `match`); a
//!   missing application state returns `false` for `storage`.
//!
//! ## Limits
//!
//! - Does not check that the memento file itself exists, only its parent
//!   directory.

/// Reports readiness for a named shared-process service (`storage`, `update`
/// or `search`).
///
/// # Errors
///
/// Does not currently return `Err`; an unknown service returns `false`.
#[tauri::command]
pub async fn shared_process_service_health(
	app_handle: tauri::AppHandle,

	service: String,
) -> Result<bool, String> {
	match service.as_str() {
		"storage" => {
			Ok(match app_handle.try_state::<Arc<ApplicationState>>() {
				Some(State) => {
					State
						.GlobalMementoPath
						.lock()
						.clone()
						.parent()
						.map(|Parent| Parent.exists())
						.unwrap_or(false)
				},

				None => false,
			})
		},

		"update" => {
			let Directory = Shared::Cache::Cache_Directory::Fn();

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

use std::sync::Arc;

use tauri::Manager;

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	Binary::IPC::Process::HealthCommand::Search::cocoon_search_service_health,
	IPC::WindServiceHandlers::UserData::Update::Shared,
};
