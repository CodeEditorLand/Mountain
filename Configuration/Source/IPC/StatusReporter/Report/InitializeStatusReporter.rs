//! # LibraryMountain::IPC::StatusReporter::Report::InitializeStatusReporter: reporter setup
//!
//! ## Contract
//!
//! - `InitializeStatusReporter(&AppHandle, Arc<ApplicationRunTime>) ->
//!   Result<(), String>`: builds
//!   `Reporter::StatusReporterReporter::Fn(runtime)` and registers a cloned
//!   handle in app state so the `mountain_*` commands can
//!   `try_state::<Reporter::StatusReporterReporter>()`.
//! - `MUST` share one set of `Arc`-backed fields between both handles
//!   (mechanism: `Reporter::Clone::Fn` clones each `Arc`).
//!
//! ## Limits
//!
//! - Always returns `Ok(())`; the `Result` matches the startup call shape.
//! - Does not attach the IPC server (`Reporter::Set::Server`), start either
//!   loop or verify that state was previously absent.

/// Builds the status reporter and manages a cloned handle in Tauri app state.
///
/// # Errors
/// Never returns `Err`; the `Result` matches the startup call shape.
pub fn InitializeStatusReporter(
	app_handle: &tauri::AppHandle,

	runtime: Arc<ApplicationRunTime>,
) -> Result<(), String> {
	dev_log!("lifecycle", "Initializing status reporter");

	app_handle.manage(Reporter::Clone::Fn(&ReporterState::Fn(runtime)));

	Ok(())
}

use std::sync::Arc;

use tauri::Manager;

use crate::{
	IPC::StatusReporter::Reporter::{
		self,
		StatusReporterReporter as ReporterState,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
