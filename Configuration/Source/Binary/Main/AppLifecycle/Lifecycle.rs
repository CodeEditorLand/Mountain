//! # LibraryMountain::Binary::Main::AppLifecycle::Lifecycle: setup lifecycle steps
//!
//! Router for the Tauri setup hook steps; each child owns one step or group of
//! steps.

/// Tauri setup hook orchestration.
#[path = "Setup.rs"]
pub mod Setup;

/// CloseRequested intercept and Cmd+W handshake.
#[path = "Close.rs"]
pub mod Close;

/// Userdata directory preparation, static root resolution and trust seeding.
#[path = "Dirs.rs"]
pub mod Dirs;

/// Setup preamble, route description and localhost URL registration.
#[path = "Prelude.rs"]
pub mod Prelude;

/// System tray, native command and IPC server registration.
#[path = "Registrations.rs"]
pub mod Registrations;

/// Environment, runtime and status/advanced/Wind service registration.
#[path = "Services.rs"]
pub mod Services;

/// Detached async post-setup service sequence.
#[path = "PostSetup.rs"]
pub mod PostSetup;

/// Server branch, main window build, reveal, menu and debug hooks.
#[path = "Window.rs"]
pub mod Window;
