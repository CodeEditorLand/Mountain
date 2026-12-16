//! # mountain_attempt_recovery: dispose and reinitialise
//!
//! ## What this is
//!
//! One Tauri command: hand the reporter in app state to
//! `Reporter::Attempt::Recovery::Fn`, which disposes and reinitialises the IPC
//! server and zeroes the error counter.
//!
//! ## What it refuses
//!
//! - A second copy of the recovery: the work belongs to the reporter.

use tauri::Manager;

use crate::{
	IPC::StatusReporter::Reporter::{Attempt, Struct as Reporter},
	dev_log,
};

#[tauri::command]
pub async fn mountain_attempt_recovery(
	app_handle:tauri::AppHandle,
) -> Result<(), String> {
	dev_log!("lifecycle", "Tauri command: attempt_recovery");

	match app_handle.try_state::<Reporter>() {
		Some(StatusReporter) => Attempt::Recovery::Fn(&StatusReporter).await,

		None => {
			Err("StatusReporter not found in application state".to_string())
		},
	}
}
