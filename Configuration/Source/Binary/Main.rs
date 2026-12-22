//! # LibraryMountain::Binary::Main: application orchestration
//!
//! ## Contract
//!
//! - Declares `Entry` (Tokio runtime, Tauri builder, event loop), `IPCCommands`
//!   (empty shim; commands live under `Binary/IPC`), `AppLifecycle` (setup
//!   hook) and `Tray` (empty shim; tray commands live under `Binary/Tray`).
//! - `Entry::Fn` logs and returns on fatal runtime or Tauri build failures; it
//!   does not panic for them.
//! - `MUST NOT` re-export child items: callers use full paths, no `pub use`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own their surfaces.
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
/// Exports `Fn()` which creates the Tokio runtime, initialises state and
/// workspace folders, builds the Tauri app and runs the event loop.
pub mod Entry;

/// Organizational shim for IPC commands.
///
/// Declares no children; the `#[tauri::command]` handlers live in the atomic
/// modules under `Binary/IPC/`.
pub mod IPCCommands;

/// Application lifecycle management.
///
/// Exports `AppLifecycleSetup()` which runs inside the Tauri setup hook:
/// tray initialization, command registration, IPC server setup, window
/// creation, environment configuration, and async service startup.
pub mod AppLifecycle;

/// Organizational shim for tray commands.
///
/// Declares no children; tray commands live in the atomic modules under
/// `Binary/Tray/`.
pub mod Tray;
