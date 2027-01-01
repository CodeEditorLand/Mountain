//! # LibraryMountain::Binary::Main::AppLifecycle::Registrations: tray, command and IPC server registration
//!
//! ## Contract
//!
//! - `Fn(App, AppHandle, ApplicationState)`: enables the system tray, registers
//!   native commands (composing the Sky command relay when
//!   `Capability/CommandRelay` is on), and registers the Mountain IPC server.
//! - Non-critical registration failures are logged only (mechanism: `match` on
//!   each register call).
//!
//! ## Reactor mode
//!
//! Under `ReactorRegistry` `CommandRegister` is an `async fn` because the
//! command registry writers are typed reactor commands. The Tauri setup hook
//! that reaches `Fn` is synchronous, so `Fn` keeps its signature and bridges
//! the async registration chain on the Tauri runtime, waiting for its result
//! before building the main window (see `RegisterCommands`).
//!
//! ## Limits
//!
//! - Does not build the main window or start backend services; `Window` and
//!   `Services` own those steps.
//!
//! Because: the command and IPC surfaces must exist before the webview loads.

/// Enables the tray and registers native commands and the IPC server.
#[Rail::gated]
pub fn Fn(
	app: &mut tauri::App,

	app_handle: &tauri::AppHandle,

	app_state: &Arc<ApplicationState>,
) {
	// -------------------------------------------------------------------------
	// [UI] [Tray] Initialize System Tray
	// -------------------------------------------------------------------------
	Hosted::Diagnostic_Verbose!(
		Hosted::Diagnostic::Code::MountainLifecycleStartupTrace,

		"[UI] [Tray] Initializing system tray...";
		"step" => "tray-initializing"
	);

	match EnableTrayFn(app) {
		Err(Error) => {
			Hosted::Diagnostic_Log!(
				Hosted::Diagnostic::Code::MountainLifecycleTrayEnableFailed,

				"[UI] [Tray] Failed to enable tray: {}",

				Error;
				"component" => "tray",

				"error" => Error
			);
		},

		Ok(_) => {},
	}

	// -------------------------------------------------------------------------
	// [Lifecycle] [Commands] Register native commands
	// -------------------------------------------------------------------------
	Hosted::Diagnostic_Verbose!(
		Hosted::Diagnostic::Code::MountainLifecycleStartupTrace,

		"[Lifecycle] [Commands] Registering native commands...";
		"step" => "commands-registering"
	);

	// This binary carries Sky, so the workbench bridge is composed in.
	// `Capability/CommandRelay` decides whether the port exists at all: in a
	// headless build this argument is `()` and no relay code, trait or
	// `sky://` string is compiled. See `Command::Composition`.
	#[Rail::when("Capability/CommandRelay")]
	let Relay: crate::Command::Composition::Relay = Some(Arc::new(
		crate::Command::Relay::SkyCommandRelay::RelaySkyCommandRelay::New(
			app_handle.clone(),
		),
	));

	#[Rail::unless("Capability/CommandRelay")]
	let Relay: crate::Command::Composition::Relay = ();

	match RegisterCommands(app_handle, app_state, Relay) {
		Err(e) => {
			Hosted::Diagnostic_Log!(
				Hosted::Diagnostic::Code::MountainLifecycleCommandRegisterFailed,

				"[Lifecycle] [Commands] Failed to register commands: {}",

				e;
				"component" => "commands",

				"error" => e
			);
		},

		Ok(_) => {},
	}

	Hosted::Diagnostic_Verbose!(
		Hosted::Diagnostic::Code::MountainLifecycleStartupTrace,

		"[Lifecycle] [Commands] Native commands registered.";
		"step" => "commands-registered"
	);

	// -------------------------------------------------------------------------
	// [Lifecycle] [IPC] Initialize IPC Server
	// -------------------------------------------------------------------------
	Hosted::Diagnostic_Verbose!(
		Hosted::Diagnostic::Code::MountainLifecycleStartupTrace,

		"[Lifecycle] [IPC] Initializing Mountain IPC Server...";
		"step" => "ipc-server-initializing"
	);

	match IPCServerRegister(app_handle) {
		Err(e) => {
			Hosted::Diagnostic_Log!(
				Hosted::Diagnostic::Code::MountainLifecycleIPCServerRegisterFailed,

				"[Lifecycle] [IPC] Failed to register IPC server: {}",

				e;
				"component" => "ipc-server",

				"error" => e
			);
		},

		Ok(_) => {},
	}
}

/// Registers the native commands, synchronously in default mode.
#[cfg(not(feature = "ReactorRegistry"))]
fn RegisterCommands(
	app_handle: &tauri::AppHandle,

	app_state: &Arc<ApplicationState>,

	Relay: crate::Command::Composition::Relay,
) -> Result<(), String> {
	CommandRegister(app_handle, app_state, Relay)
}

/// Registers the native commands, awaiting the reactor-backed writers under
/// `ReactorRegistry`.
///
/// # Sync-to-async bridge
///
/// The Tauri setup hook (and therefore this registration step) is synchronous,
/// while `CommandRegister` is `async` in reactor mode. The async chain is
/// spawned on the Tauri runtime and this function waits on a synchronous
/// channel for its result. That keeps the default mode's ordering guarantee:
/// the command surface exists before `Setup::Fn` builds the main window. The
/// spawned future owns clones of the handle and state and the `Relay`, so it
/// is `Send + 'static`; blocking the main thread here cannot deadlock the
/// multi-threaded Tauri runtime that drives the registry actors.
#[cfg(feature = "ReactorRegistry")]
fn RegisterCommands(
	app_handle: &tauri::AppHandle,

	app_state: &Arc<ApplicationState>,

	Relay: crate::Command::Composition::Relay,
) -> Result<(), String> {
	let Handle = app_handle.clone();

	let State = Arc::clone(app_state);

	let (Done, Wait) = std::sync::mpsc::sync_channel::<Result<(), String>>(1);

	Hosted::Execution::Spawn::Tauri(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			let _ = Done.send(CommandRegister(&Handle, &State, Relay).await);
		},
	);

	Wait.recv().unwrap_or_else(|_| {
		Err("command registration task ended without a result".to_string())
	})
}

use std::sync::Arc;

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	Binary::{
		Host::Tray::EnableTray::Fn as EnableTrayFn,
		Register::{
			CommandRegister::CommandRegister,
			IPCServerRegister::IPCServerRegister,
		},
	},
};
