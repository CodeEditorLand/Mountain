//! # LibraryMountain::Binary::Main::AppLifecycle::Setup: Tauri setup hook orchestration
//!
//! ## Contract
//!
//! - `Fn(<App>, <AppHandle>, <LocalhostURL>, <Scheduler>, <State>) ->
//!   Result<(), Box<dyn Error>>`: runs the setup sequence: localhost URL
//!   registration, tray, command registration, IPC server, main window, menu,
//!   debug DevTools/DebugServer, CloseRequested intercept and Destroyed
//!   extension-lock cleanup, readiness-gated deep-link delivery, userdata
//!   directories, memento hydration, environment/runtime creation, status
//!   reporter, advanced features, Wind sync and async post-setup services.
//! - MUST NOT seed workspace trust: the stock workbench trust flow owns the
//!   decision and the upstream `security.workspace.trust.enabled` default
//!   (`true`) applies; no trust setting is written into User/settings.json.
//! - MUST propagate window-build failure: WindowBuild errors return Err.
//!
//! ## Limits
//!
//! - Non-critical registration failures are logged only.
//! - Post-setup services run in a detached async task.

/// Sets up the application lifecycle during Tauri initialization.
///
/// Coordinates tray initialisation, command registration, IPC server setup,
/// main window build, userdata directory preparation, environment and runtime
/// creation, status reporter, advanced features, Wind sync and the async
/// post-setup service sequence (configuration, extension scan, Vine, Cocoon,
/// Air, lifecycle phase fallbacks).
///
/// # Errors
///
/// Returns an error when the main window cannot be built (`WindowBuild`).
#[Rail::gated]
pub fn Fn(
	app: &mut tauri::App,

	app_handle: tauri::AppHandle,

	localhost_url: String,

	Route: crate::Route::Record::RouteRecordRow,

	scheduler: Arc<Scheduler>,

	app_state: Arc<ApplicationState>,
) -> Result<(), Box<dyn std::error::Error>> {
	super::Prelude::Fn(&localhost_url, &Route);

	// Opt-in OS protocol registration (`RegisterProtocol`); a no-op unless the
	// setting is explicitly enabled. Runs at most once per app lifetime.
	crate::Binary::Host::DeepLink::Register::Fn();

	let app_handle_for_setup = app_handle.clone();

	TraceStep!("[Lifecycle] [Setup] AppHandle acquired.");

	super::Registrations::Fn(app, &app_handle_for_setup, &app_state);

	super::Close::Intercept::Fn(
		super::Window::Fn(app, &app_handle_for_setup, localhost_url, &Route)?
			.as_ref(),
	);

	// Start the readiness-gated deep-link flusher. Startup argv targets and
	// argv forwarded by a second instance are queued in `Deliver`; the flusher
	// emits them once the workbench reaches Restored (phase 3).
	crate::Binary::Host::SingleInstance::Deliver::Start::Fn(
		app_handle_for_setup.clone(),
		app_state.clone(),
	);

	let DirsReady = super::Dirs::Resolve::Fn(app, &app_state);

	let Environment = super::Services::Fn(
		&app_handle_for_setup,
		&scheduler,
		&app_state,
		&Route,
	);

	// Watch the stock renderer's `content.trust.model.key` write so a trust
	// decision taken in the workbench hydrates into `WorkspaceState` and
	// global storage (and notifies the extension host) while the app runs.
	crate::Environment::Workspace::WorkspaceProvider::Trust::WatchWorkspaceTrustBridge::Fn(
		Environment.clone(),
	);

	super::PostSetup::Fn(app_handle_for_setup, Environment, Route, DirsReady);

	Ok(())
}

use std::sync::Arc;

use Echo::Scheduler::EchoScheduler as Scheduler;

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	dev_log,
};
