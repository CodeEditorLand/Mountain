//! # LibraryMountain::IPC::StatusReporter::Command::ServiceInfo: lookup
//!
//! ## Contract
//!
//! - `mountain_get_service_info(app_handle, service_name) ->`
//!   `Result<Option<ServiceInfo>, String>`: hands the `Reporter` in app state
//!   and the requested name to `Reporter::Read::Service::Fn`.
//! - Refuses when `Reporter` is absent from app state (mechanism: `match` on
//!   `try_state` returns `Err("StatusReporter not found in application
//!   state")`).
//!
//! ## Limits
//!
//! - Lookup semantics belong to `Reporter::Read::Service::Fn`; `None` means the
//!   service is not known.
//! - The function name is a Tauri wire command pinned by Sky.

/// Tauri command that looks up one discovered service by name.
///
/// # Errors
/// Returns a string error when the reporter is absent or the lookup fails.
#[tauri::command]
pub async fn mountain_get_service_info(
	app_handle: tauri::AppHandle,

	service_name: String,
) -> Result<Option<ServiceInfo>, String> {
	dev_log!("lifecycle", "Tauri command: get_service_info");

	match app_handle.try_state::<Reporter>() {
		Some(StatusReporter) => {
			Read::Service::Fn(&StatusReporter, &service_name).await
		},

		None => {
			Err("StatusReporter not found in application state".to_string())
		},
	}
}

use tauri::Manager;

use crate::{
	IPC::StatusReporter::{
		Reporter::{Read, StatusReporterReporter as Reporter},
		ServiceInfo::HealthServiceInfoRow as ServiceInfo,
	},
	dev_log,
};
