//! # Mountain::Binary::Main: application orchestration
//!
//! ## What this is
//!
//! Application orchestration layer for the Mountain desktop app, declaring
//! `Entry` (Tokio runtime creation + Tauri builder), `IPCCommands` (all
//! `#[tauri::command]` handlers), `AppLifecycle` (setup hook: tray, command
//! registration, IPC server, window, service startup) and `Tray`
//! (`SwitchTrayIcon`); `Entry::Fn` panics on fatal errors and callers use full
//! paths, no `pub use`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own their
//!   surfaces.
//! Schema index: this file declares its children and holds no definition of its
//! own.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments
)]

/// Main application entry point.
///
/// Exports `Fn()` which creates the Tokio runtime, initializes application
/// state, constructs the Tauri builder, and runs the event loop.
pub mod Entry;

/// IPC command handlers.
///
/// All `#[tauri::command]` functions providing the frontend-to-backend
/// invoke bridge: workbench configuration, IPC messaging, Wind desktop
/// integration, configuration management, status reporting, performance
/// monitoring, collaboration, and document synchronization.
pub mod IPCCommands;

/// Application lifecycle management.
///
/// Exports `AppLifecycleSetup()` which runs inside the Tauri setup hook:
/// tray initialization, command registration, IPC server setup, window
/// creation, environment configuration, and async service startup.
pub mod AppLifecycle;

/// System tray commands.
///
/// Exports the `SwitchTrayIcon()` Tauri command for switching the system
/// tray icon based on the active theme (light or dark mode).
pub mod Tray;
