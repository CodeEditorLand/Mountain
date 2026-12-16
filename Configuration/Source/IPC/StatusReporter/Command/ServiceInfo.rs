//! # mountain_get_service_info: one discovered service
//!
//! ## What this is
//!
//! One Tauri command: hand the reporter in app state and the requested name
//! to `Reporter::ReadServiceInfo::Fn`.
//!
//! ## What it refuses
//!
//! - A second copy of the lookup: the work belongs to the reporter.

use tauri::Manager;

use crate::{
	IPC::StatusReporter::{
		Reporter::{Read, Struct as Reporter},
		ServiceInfo::Struct as ServiceInfo,
	},
	dev_log,
};

#[tauri::command]
pub async fn mountain_get_service_info(
	app_handle:tauri::AppHandle,

	service_name:String,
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
