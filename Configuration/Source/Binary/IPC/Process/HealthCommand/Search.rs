//! # LibraryMountain::Binary::IPC::Process::HealthCommand::Search: search service health probe
//!
//! ## Contract
//!
//! - `cocoon_search_service_health(app_handle) -> Result<bool, String>`: true
//!   when the runtime state is present and either no workspace folder is open
//!   or at least one open folder resolves to an existing directory; false when
//!   the runtime state is absent.
//! - Refuses fabricated readiness: a missing runtime, or open folders none of
//!   which resolves to a directory, returns `false` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not inspect the search index or query service health beyond folder
//!   existence.

/// Reports search-service readiness from the runtime state and open workspace
/// folders.
///
/// # Errors
///
/// Does not currently return `Err`.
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

use std::sync::Arc;

use tauri::Manager;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
