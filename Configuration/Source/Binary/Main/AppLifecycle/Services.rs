//! # LibraryMountain::Binary::Main::AppLifecycle::Services: environment, runtime and service registration
//!
//! ## Contract
//!
//! - `Fn(AppHandle, Scheduler, ApplicationState, Route) ->
//!   Arc<MountainEnvironment>`: creates `MountainEnvironment` and
//!   `ApplicationRunTime`, manages the runtime on the app handle, registers the
//!   status reporter and advanced features, and registers Wind advanced sync
//!   when `Route::Branch::Predicate::Uses_Shims::Fn` is true.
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

/// Creates the environment/runtime and registers lifecycle IPC services.
pub fn Fn(
	app_handle:&tauri::AppHandle,

	scheduler:&Arc<Scheduler>,

	app_state:&Arc<ApplicationState>,

	Route:&crate::Route::Record::RouteRecordRow,
) -> Arc<MountainEnvironment> {

	// -------------------------------------------------------------------------
	// [Backend] [Environment] Mountain environment
	// -------------------------------------------------------------------------
	Hosted::Diagnostic_Verbose!(
		Hosted::Diagnostic::Code::MountainLifecycleStartupTrace,

		"[Backend] [Env] Creating MountainEnvironment...";
		"step" => "environment-creating"
	);

	let Environment = Arc::new(MountainEnvironment::Create(
		app_handle.clone(),

		app_state.clone(),
	));

	Hosted::Diagnostic_Verbose!(
		Hosted::Diagnostic::Code::MountainLifecycleStartupTrace,

		"[Backend] [Env] MountainEnvironment ready.";
		"step" => "environment-ready"
	);

	// -------------------------------------------------------------------------
	// [Backend] [Runtime] ApplicationRunTime
	// -------------------------------------------------------------------------
	Hosted::Diagnostic_Verbose!(
		Hosted::Diagnostic::Code::MountainLifecycleStartupTrace,

		"[Backend] [Runtime] Creating ApplicationRunTime...";
		"step" => "runtime-creating"
	);

	let Runtime = Arc::new(ApplicationRunTime::Create(
		scheduler.clone(),

		Environment.clone(),
	));

	app_handle.manage(Runtime.clone());

	Hosted::Diagnostic_Verbose!(
		Hosted::Diagnostic::Code::MountainLifecycleStartupTrace,

		"[Backend] [Runtime] ApplicationRunTime managed.";
		"step" => "runtime-managed"
	);

	// -------------------------------------------------------------------------
	// [Lifecycle] [IPC] Initialize Status Reporter
	// -------------------------------------------------------------------------
	match StatusReporterRegister(app_handle, Runtime.clone()) {
		Err(e) => {
			Hosted::Diagnostic_Log!(
				Hosted::Diagnostic::Code::MountainLifecycleStatusReporterRegisterFailed,

				"[Lifecycle] [IPC] Failed to initialize status reporter: {}",

				e;
				"component" => "status-reporter",

				"error" => e
			);
		},

		Ok(_) => {},
	}

	// -------------------------------------------------------------------------
	// [Lifecycle] [IPC] Initialize Advanced Features
	// -------------------------------------------------------------------------
	match AdvancedFeaturesRegister(app_handle, Runtime.clone()) {
		Err(e) => {
			Hosted::Diagnostic_Log!(
				Hosted::Diagnostic::Code::MountainLifecycleAdvancedFeaturesRegisterFailed,

				"[Lifecycle] [IPC] Failed to initialize advanced features: {}",

				e;
				"component" => "advanced-features",

				"error" => e
			);
		},

		Ok(_) => {},
	}

	// -------------------------------------------------------------------------
	// [Lifecycle] [IPC] Initialize Wind Advanced Sync
	// -------------------------------------------------------------------------
	if crate::Route::Branch::Predicate::Uses_Shims::Fn(Route) {
		match WindSyncRegister(app_handle, Runtime.clone()) {
			Err(e) => {
				Hosted::Diagnostic_Log!(
					Hosted::Diagnostic::Code::MountainLifecycleWindSyncRegisterFailed,

					"[Lifecycle] [IPC] Failed to initialize wind advanced sync: {}",

					e;
					"component" => "wind-sync",

					"error" => e
				);
			},

			Ok(_) => {},
		}
	} else {
		Hosted::Diagnostic_Log!(
			Hosted::Diagnostic::Code::MountainLifecycleWindShimsSkipped,

			"[Route] Wind shims SKIPPED for {} (Workbench={})",

			Route.Route,

			crate::Route::Dimension::Workbench::As_Str::Fn(Route.Workbench);
			"route" => &Route.Route,

			"workbench" => crate::Route::Dimension::Workbench::As_Str::Fn(Route.Workbench)
		);
	}

	Environment
}

use std::sync::Arc;

use tauri::Manager;

use Echo::Scheduler::EchoScheduler as Scheduler;

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	Binary::Register::{
		AdvancedFeaturesRegister::AdvancedFeaturesRegister,
		StatusReporterRegister::StatusReporterRegister,
		WindSyncRegister::WindSyncRegister,
	},
	Environment::MountainEnvironment::MountainEnvironment,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
