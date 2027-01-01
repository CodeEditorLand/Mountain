//! # LibraryMountain::IPC::StatusReporter::Command::DiscoverServices: discovery
//!
//! ## Contract
//!
//! - `mountain_discover_services(app_handle) ->` `Result<Vec<ServiceInfo>,
//!   String>`: hands the `Reporter` in app state to
//!   `Reporter::Discover::Service::Fn` and returns the measured
//!   `ServiceInfo::HealthServiceInfoRow` list.
//! - Refuses when `Reporter` is absent from app state (mechanism: `match` on
//!   `try_state` returns `Err("StatusReporter not found in application
//!   state")`).
//!
//! ## Limits
//!
//! - Discovery semantics belong to `Reporter::Discover::Service::Fn`.
//! - The function name is a Tauri wire command pinned by Sky.

/// Tauri command that runs one service discovery pass.
///
/// # Errors
/// Returns a string error when the reporter is absent or discovery fails.
#[tauri::command]
pub async fn mountain_discover_services(
	app_handle: tauri::AppHandle,
) -> Result<Vec<ServiceInfo>, String> {
	dev_log!("lifecycle", "Tauri command: discover_services");

	match app_handle.try_state::<Reporter>() {
		Some(StatusReporter) => Discover::Service::Fn(&StatusReporter).await,

		None => {
			Err("StatusReporter not found in application state".to_string())
		},
	}
}

use tauri::Manager;

use crate::{
	IPC::StatusReporter::{
		Reporter::{Discover, StatusReporterReporter as Reporter},
		ServiceInfo::HealthServiceInfoRow as ServiceInfo,
	},
	dev_log,
};
