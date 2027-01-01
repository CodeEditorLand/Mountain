//! # LibraryMountain::IPC::StatusReporter::Command::ServiceRegistry: registry command
//!
//! ## Contract
//!
//! - `mountain_get_service_registry(app_handle) ->` `Result<ServiceRegistry,
//!   String>`: hands the `Reporter` in app state to
//!   `Reporter::Read::Registry::Fn` and returns the snapshot.
//! - Refuses when `Reporter` is absent from app state (mechanism: `match` on
//!   `try_state` returns `Err("StatusReporter not found in application
//!   state")`).
//!
//! ## Limits
//!
//! - Returns the cached registry only; it does not trigger discovery.
//! - The function name is a Tauri wire command pinned by Sky.

/// Tauri command that returns the whole discovered service registry.
///
/// # Errors
/// Returns a string error when the reporter is absent or the registry cannot be
/// read.
#[tauri::command]
pub async fn mountain_get_service_registry(
	app_handle:tauri::AppHandle,
) -> Result<ServiceRegistry, String> {

	dev_log!("lifecycle", "Tauri command: get_service_registry");

	match app_handle.try_state::<Reporter>() {
		Some(StatusReporter) => Read::Registry::Fn(&StatusReporter).await,

		None => {
			Err("StatusReporter not found in application state".to_string())
		},
	}
}

use tauri::Manager;

use crate::{
	IPC::StatusReporter::{
		Reporter::{Read, StatusReporterReporter as Reporter},
		ServiceRegistry::HealthServiceRegistryRow as ServiceRegistry,
	},
	dev_log,
};
