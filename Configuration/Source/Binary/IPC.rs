//! # LibraryMountain::Binary::IPC: frontend Tauri command surface
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
//!
//! ## Contract
//!
//! - Declares the `#[tauri::command]` handler categories exposed to the
//!   frontend: `Configuration`, `Status`, `Message`, `Workspace` and `Process`;
//!   each child owns one command or command family.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its command.

/// Configuration load, update, sync and status commands.
pub mod Configuration;

/// IPC server status, performance and cache statistics commands.
pub mod Status;

/// Message receive, invoke, subscription and sync commands.
pub mod Message;

/// Workspace folder and renderer dev-log commands.
pub mod Workspace;

/// Process and health probe commands.
pub mod Process;
