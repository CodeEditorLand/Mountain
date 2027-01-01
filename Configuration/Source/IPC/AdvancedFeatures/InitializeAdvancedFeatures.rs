//! # LibraryMountain::IPC::AdvancedFeatures::InitializeAdvancedFeatures: bootstrap
//!
//! ## Contract
//!
//! - `InitializeAdvancedFeatures(&AppHandle, Arc<ApplicationRunTime>) ->
//!   Result<(), String>`: constructs `Features::AdvancedFeaturesFeatures`,
//!   manages a clone in Tauri state and spawns a task that calls
//!   `StartMonitoring`.
//! - Always returns `Ok(())`; no `Err` is constructed (mechanism: the only
//!   return statement is `Ok(())`).
//! - A `StartMonitoring` error is logged inside the spawned task.
//!
//! ## Limits
//!
//! - The monitor start is fire-and-forget; the caller cannot observe whether
//!   monitoring started.

/// Register the advanced-feature state and start its monitors in a spawned
/// task.
pub fn InitializeAdvancedFeatures(
	app_handle: &tauri::AppHandle,

	runtime: Arc<ApplicationRunTime>,
) -> Result<(), String> {
	dev_log!("lifecycle", "Initializing advanced IPC features");

	let features = Features::new(runtime);

	app_handle.manage(features.clone());

	let features_clone = features.clone();

	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			match features_clone.StartMonitoring().await {
				Err(e) => {
					dev_log!(
						"ipc",
						"error: [AdvancedFeatures] Failed to start monitoring: {}",
						e
					);
				},

				Ok(_) => {},
			}
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");

	Ok(())
}

use std::sync::Arc;

use tauri::Manager;

use crate::{
	IPC::AdvancedFeatures::Features::AdvancedFeaturesFeatures as Features,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
