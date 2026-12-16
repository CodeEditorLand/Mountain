//! # mountain_get_service_registry: the whole registry
//!
//! ## What this is
//!
//! One Tauri command: hand the reporter in app state to
//! `Reporter::ReadServiceRegistry::Fn` and return the snapshot.
//!
//! ## What it refuses
//!
//! - A second copy of the read: the work belongs to the reporter.

use tauri::Manager;

use crate::{
	IPC::StatusReporter::{
		Reporter::{Read, Struct as Reporter},
		ServiceRegistry::Struct as ServiceRegistry,
	},
	dev_log,
};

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
