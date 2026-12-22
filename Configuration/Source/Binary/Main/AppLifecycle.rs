//! # LibraryMountain::Binary::Main::AppLifecycle: Tauri setup hook orchestration
//!
//! ## Contract
//!
//! - `AppLifecycleSetup(<App>, <AppHandle>, <LocalhostURL>, <Scheduler>,
//!   <State>) -> Result<(), Box<dyn Error>>`: runs the setup sequence:
//!   localhost URL registration, tray, command registration, IPC server, main
//!   window, menu, debug DevTools/DebugServer, CloseRequested intercept and
//!   Destroyed extension-lock cleanup,
//!   readiness-gated deep-link delivery, userdata directories, memento
//!   hydration, environment/runtime creation, status reporter, advanced
//!   features, Wind sync and async post-setup services. It also calls
//!   `DeepLink::Register::MaybeRegister` once (no-op unless `RegisterProtocol`
//!   is explicitly enabled).
//! - `MUST` seed `Common::Profile::Layout::TrustSettingKey` (`false`) into the
//!   user settings file when absent so workspace trust does not disable in-repo
//!   built-in extensions.
//! - `MUST` propagate window-build failure: `WindowBuild` errors return `Err`.
//! - `Disable=true` (env `Common::Probe::Diagnostics::Variable_Disable`,
//!   case-insensitive) skips the CloseRequested intercept and the Cocoon/Air
//!   sidecar spawns; non-critical setup failures are logged and startup
//!   continues. `Inspect` (`Common::Probe::Diagnostics::Variable_Inspect`)
//!   gates debug-build DevTools auto-open.
//! - When `LandDevURL` is set and non-empty, `DevSkyTargetDir` walks the
//!   executable ancestry for the Land repo's `Element/Sky/Target` (directly or
//!   via `pnpm-workspace.yaml`) and uses it as the `ApplicationRoot`; when not
//!   found (or in non-dev runs) the existing Tauri resource-dir / bundle /
//!   monorepo / exe-parent resolution stays in force.
//! - Schema index: declares the lifecycle step leaves `Close`, `Dirs`, `Gate`,
//!   `Memento`, `PostSetup`, `Prelude`, `Registrations`, `Services` and
//!   `Window`; `AppLifecycleSetup` delegates to them in order.
//!
//! ## Limits
//!
//! - Non-critical registration failures (tray, commands, IPC server, status
//!   reporter, advanced features, Wind sync) are logged only.
//! - Post-setup services run in a detached async task; `AppLifecycleSetup`
//!   returns before they finish.
//! - `Implementation detail:` `IsLandDisabled`, `DevSkyTargetDir` and
//!   `TraceStep!` serve `AppLifecycleSetup` only.

use std::sync::Arc;

use Echo::Scheduler::Struct as Scheduler;

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	dev_log,
};

/// Logs a lifecycle checkpoint through `dev_log!`.
macro_rules! TraceStep {

	($($arg:tt)*) => {{

		dev_log!("lifecycle", $($arg)*);
	}};
}

/// CloseRequested intercept and Cmd+W handshake.
pub mod Close;

/// Userdata directory preparation, static root resolution and trust seeding.
pub mod Dirs;

/// Land customisation disable gate.
pub mod Gate;

/// Global memento path and boot-time hydration.
pub mod Memento;

/// Detached async post-setup service sequence.
pub mod PostSetup;

/// Setup preamble, route description and localhost URL registration.
pub mod Prelude;

/// System tray, native command and IPC server registration.
pub mod Registrations;

/// Environment, runtime and status/advanced/Wind service registration.
pub mod Services;

/// Server branch, main window build, reveal, menu and debug hooks.
pub mod Window;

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
pub fn AppLifecycleSetup(
	app:&mut tauri::App,

	app_handle:tauri::AppHandle,

	localhost_url:String,

	Route:crate::Route::Struct,

	scheduler:Arc<Scheduler>,

	app_state:Arc<ApplicationState>,
) -> Result<(), Box<dyn std::error::Error>> {
	Prelude::Fn(&localhost_url, &Route);

	// Opt-in OS protocol registration (`RegisterProtocol`); a no-op unless the
	// setting is explicitly enabled. Runs at most once per app lifetime.
	crate::Binary::DeepLink::Register::MaybeRegister();

	let app_handle_for_setup = app_handle.clone();

	TraceStep!("[Lifecycle] [Setup] AppHandle acquired.");

	Registrations::Fn(app, &app_handle_for_setup, &app_state);

	let MainWindow =
		Window::Fn(app, &app_handle_for_setup, localhost_url, &Route)?;

	Close::Fn(MainWindow.as_ref());

	// Start the readiness-gated deep-link flusher. Startup argv targets and
	// argv forwarded by a second instance are queued in `Deliver`; the flusher
	// emits them once the workbench reaches Restored (phase 3).
	crate::Binary::SingleInstance::Deliver::Start(
		app_handle_for_setup.clone(),
		app_state.clone(),
	);

	let DirsReady = Dirs::Fn(app, &app_state);

	let Environment =
		Services::Fn(&app_handle_for_setup, &scheduler, &app_state, &Route);

	PostSetup::Fn(app_handle_for_setup, Environment, Route, DirsReady);

	Ok(())
}
