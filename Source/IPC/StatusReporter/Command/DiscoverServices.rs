//! # mountain_discover_services: one discovery pass
//!
//! ## What this is
//!
//! One Tauri command: hand the reporter in app state to
//! `Reporter::Discover::Service::Fn` and return the `ServiceInfo::Struct` list
//! it measured.
//!
//! ## What it refuses
//!
//! - A second copy of the pass: the work belongs to the reporter.

use tauri::Manager;

use crate::{
	IPC::StatusReporter::{
		Reporter::{Discover, Struct as Reporter},
		ServiceInfo::Struct as ServiceInfo,
	},
	dev_log,
};

#[tauri::command]
pub async fn mountain_discover_services(
	app_handle:tauri::AppHandle,
) -> Result<Vec<ServiceInfo>, String> {
	dev_log!("lifecycle", "Tauri command: discover_services");

	match app_handle.try_state::<Reporter>() {
		Some(StatusReporter) => Discover::Service::Fn(&StatusReporter).await,

		None => {
			Err("StatusReporter not found in application state".to_string())
		},
	}
}
