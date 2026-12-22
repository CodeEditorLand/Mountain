//! # Mountain::Binary::Main::AppLifecycle::Services: environment, runtime and service registration
//!
//! ## Contract
//!
//! - `Fn(AppHandle, Scheduler, ApplicationState, Route) -> Arc<MountainEnvironment>`:
//!   creates `MountainEnvironment` and `ApplicationRunTime`, manages the
//!   runtime on the app handle, registers the status reporter and advanced
//!   features, and registers Wind advanced sync when `Route::Uses_Shims` is
//!   true.
//! - Non-critical registration failures (status reporter, advanced features,
//!   Wind sync) are logged only (mechanism: `match` on each register call).
//!
//! ## Limits
//!
//! - Does not spawn sidecars or run configuration/extension setup; `PostSetup`
//!   owns those steps.
//!
//! Because: the runtime must be managed and the IPC registries populated before
//! the async post-setup sequence starts.

use std::sync::Arc;

use tauri::Manager;
use Echo::Scheduler::Struct as Scheduler;

use crate::dev_log;
use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	Binary::Register::AdvancedFeaturesRegister::AdvancedFeaturesRegister,
	Binary::Register::StatusReporterRegister::StatusReporterRegister,
	Binary::Register::WindSyncRegister::WindSyncRegister,
	Environment::MountainEnvironment::MountainEnvironment,
	RunTime::ApplicationRunTime::ApplicationRunTime,
};

/// Creates the environment/runtime and registers lifecycle IPC services.
pub fn Fn(
	app_handle:&tauri::AppHandle,
	scheduler:&Arc<Scheduler>,
	app_state:&Arc<ApplicationState>,
	Route:&crate::Route::Struct,
) -> Arc<MountainEnvironment> {
	// -------------------------------------------------------------------------
	// [Backend] [Environment] Mountain environment
	// -------------------------------------------------------------------------
	dev_log!("lifecycle", "[Backend] [Env] Creating MountainEnvironment...");

	let Environment = Arc::new(MountainEnvironment::Create(
		app_handle.clone(),
		app_state.clone(),
	));

	dev_log!("lifecycle", "[Backend] [Env] MountainEnvironment ready.");

	// -------------------------------------------------------------------------
	// [Backend] [Runtime] ApplicationRunTime
	// -------------------------------------------------------------------------
	dev_log!("lifecycle", "[Backend] [Runtime] Creating ApplicationRunTime...");

	let Runtime = Arc::new(ApplicationRunTime::Create(
		scheduler.clone(),
		Environment.clone(),
	));

	app_handle.manage(Runtime.clone());

	dev_log!("lifecycle", "[Backend] [Runtime] ApplicationRunTime managed.");

	// -------------------------------------------------------------------------
	// [Lifecycle] [IPC] Initialize Status Reporter
	// -------------------------------------------------------------------------
	match StatusReporterRegister(app_handle, Runtime.clone()) {
		Err(e) => {
			dev_log!(
				"lifecycle",
				"error: [Lifecycle] [IPC] Failed to initialize status \
				 reporter: {}",
				e
			);
		},

		Ok(_) => {},
	}

	// -------------------------------------------------------------------------
	// [Lifecycle] [IPC] Initialize Advanced Features
	// -------------------------------------------------------------------------
	match AdvancedFeaturesRegister(app_handle, Runtime.clone()) {
		Err(e) => {
			dev_log!(
				"lifecycle",
				"error: [Lifecycle] [IPC] Failed to initialize advanced \
				 features: {}",
				e
			);
		},

		Ok(_) => {},
	}

	// -------------------------------------------------------------------------
	// [Lifecycle] [IPC] Initialize Wind Advanced Sync
	// -------------------------------------------------------------------------
	if crate::Route::Uses_Shims(Route) {
		match WindSyncRegister(app_handle, Runtime.clone()) {
			Err(e) => {
				dev_log!(
					"lifecycle",
					"error: [Lifecycle] [IPC] Failed to initialize wind \
					 advanced sync: {}",
					e
				);
			},

			Ok(_) => {},
		}
	} else {
		dev_log!(
			"lifecycle",
			"[Route] Wind shims SKIPPED for {} (Workbench={})",
			Route.Route,
			crate::Route::Workbench::As_Str(Route.Workbench)
		);
	}

	Environment
}
