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
//! ## Limits
//!
//! - Does not build the main window or start backend services; `Window` and
//!   `Services` own those steps.
//!
//! Because: the command and IPC surfaces must exist before the webview loads.

/// Enables the tray and registers native commands and the IPC server.
#[Rail::gated]
pub fn Fn(
	app:&mut tauri::App,

	app_handle:&tauri::AppHandle,

	app_state:&Arc<ApplicationState>,
) {
	// -------------------------------------------------------------------------
	// [UI] [Tray] Initialize System Tray
	// -------------------------------------------------------------------------
	dev_log!("lifecycle", "[UI] [Tray] Initializing system tray...");

	match EnableTrayFn(app) {
		Err(Error) => {
			dev_log!(
				"lifecycle",
				"error: [UI] [Tray] Failed to enable tray: {}",
				Error
			);
		},

		Ok(_) => {},
	}

	// -------------------------------------------------------------------------
	// [Lifecycle] [Commands] Register native commands
	// -------------------------------------------------------------------------
	dev_log!(
		"lifecycle",
		"[Lifecycle] [Commands] Registering native commands..."
	);

	// This binary carries Sky, so the workbench bridge is composed in.
	// `Capability/CommandRelay` decides whether the port exists at all: in a
	// headless build this argument is `()` and no relay code, trait or
	// `sky://` string is compiled. See `Command::Composition`.
	#[Rail::when("Capability/CommandRelay")]
	let Relay:crate::Command::Composition::Relay = Some(Arc::new(
		crate::Command::Relay::SkyCommandRelay::Struct::New(app_handle.clone()),
	));

	#[Rail::unless("Capability/CommandRelay")]
	let Relay:crate::Command::Composition::Relay = ();

	match CommandRegister(app_handle, app_state, Relay) {
		Err(e) => {
			dev_log!(
				"lifecycle",
				"error: [Lifecycle] [Commands] Failed to register commands: {}",
				e
			);
		},

		Ok(_) => {},
	}

	dev_log!("lifecycle", "[Lifecycle] [Commands] Native commands registered.");

	// -------------------------------------------------------------------------
	// [Lifecycle] [IPC] Initialize IPC Server
	// -------------------------------------------------------------------------
	dev_log!(
		"lifecycle",
		"[Lifecycle] [IPC] Initializing Mountain IPC Server..."
	);

	match IPCServerRegister(app_handle) {
		Err(e) => {
			dev_log!(
				"lifecycle",
				"error: [Lifecycle] [IPC] Failed to register IPC server: {}",
				e
			);
		},

		Ok(_) => {},
	}
}

use std::sync::Arc;

use crate::{
	ApplicationState::State::ApplicationState::Struct as ApplicationState,
	Binary::{
		Host::Tray::EnableTray::Fn as EnableTrayFn,
		Register::{
			CommandRegister::CommandRegister,
			IPCServerRegister::IPCServerRegister,
		},
	},
	dev_log,
};
