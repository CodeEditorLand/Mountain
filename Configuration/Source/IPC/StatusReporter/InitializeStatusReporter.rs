//! # InitializeStatusReporter: construct and manage the reporter
//!
//! ## What this is
//!
//! Bootstrap helper: build the `Reporter::Struct`, then manage a second
//! handle over the same shared state so the `mountain_*` commands can
//! `try_state::<ReporterState>()`.
//!
//! ## What it refuses
//!
//! - A second reporter: both handles share one set of `Arc`s.

use std::sync::Arc;

use tauri::Manager;

use crate::{
	IPC::StatusReporter::Reporter::{self, Struct as ReporterState},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

pub fn initialize_status_reporter(
	app_handle:&tauri::AppHandle,

	runtime:Arc<ApplicationRunTime>,
) -> Result<(), String> {
	dev_log!("lifecycle", "Initializing status reporter");

	let StatusReporter = ReporterState::Fn(runtime);

	app_handle.manage(Reporter::Clone::Fn(&StatusReporter));

	Ok(())
}
