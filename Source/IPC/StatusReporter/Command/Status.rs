//! `mountain_get_ipc_status` Tauri command - one-shot status
//! report (basic IPC slice only).

use tauri::Manager;

use crate::{
	IPC::StatusReporter::Reporter::{Generate, Struct as Reporter},
	dev_log,
};

#[tauri::command]
pub async fn mountain_get_ipc_status(
	app_handle:tauri::AppHandle,
) -> Result<serde_json::Value, String> {
	dev_log!("lifecycle", "Tauri command: get_ipc_status");

	match app_handle.try_state::<Reporter>() {
		Some(StatusReporter) => {
			Generate::Report::Fn(&StatusReporter).await.map(|Report| {
				serde_json::to_value(Report).unwrap_or(serde_json::Value::Null)
			})
		},

		None => {
			Err("StatusReporter not found in application state".to_string())
		},
	}
}
