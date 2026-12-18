//! # Mountain::Binary::IPC::HealthCommand::Search
//!
//! ## What this is
//!
//! Tauri command `cocoon_search_service_health`: reports whether the search
//! service is ready: the runtime state is present and either no workspace
//! folder is open or at least one open folder resolves to an existing
//! directory.
//!
//! ## What it refuses
//!
//! - No fabricated readiness: a missing runtime or only-missing folders answer
//!   `false`.

use std::sync::Arc;

use tauri::Manager;

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

#[tauri::command]
pub async fn cocoon_search_service_health(
	app_handle:tauri::AppHandle,
) -> Result<bool, String> {
	match app_handle.try_state::<Arc<ApplicationRunTime>>() {
		Some(RunTime) => {
			let Folders = RunTime
				.Environment
				.ApplicationState
				.Workspace
				.GetWorkSpaceFolders();

			match Folders.is_empty() {
				true => Ok(true),

				false => {
					Ok(Folders.iter().any(|Folder| {
						match Folder.URI.to_file_path() {
							Ok(Path) => Path.is_dir(),

							Err(_) => false,
						}
					}))
				},
			}
		},

		None => Ok(false),
	}
}
