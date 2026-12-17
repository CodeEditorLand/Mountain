//! # Mountain::Library: native backend for Land
//!
//! ## What this is
//!
//! Mountain is the Rust/Tauri editor host: hosts the UI webview, runs the
//! Cocoon extension host over gRPC, does native async file I/O, native PTY
//! terminals and OS-keychain secrets; expresses logic as `Common`
//! `Action::Struct`s run by `ApplicationRunTime` over one thread-safe
//! `ApplicationState`; declares `Template`, `Assembly`, `ApplicationState`,
//! `Environment`, `RunTime`, `IPC`, `Air`, `Vine`, `RPC`, `ProcessManagement`,
//! `FileSystem`, `ExtensionManagement`, `Command`, `Track`, `Workspace`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   subsystem.
//! Schema index: this file declares its children and holds no definition of its
//! own.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

// Core Infrastructure

/// Crate-specific lexemes for Mountain's parameter extraction.
#[macro_use]
pub mod Template;

pub mod Assembly;

/// Centralized, thread-safe application state managed by Tauri.
#[macro_use]
pub mod IPC;

#[macro_use]
pub mod Track;

pub mod ApplicationState;

/// Capability providers: file system, process, terminal, and extension host.
pub mod Environment;

/// Effect execution engine that drives `Action::Struct` pipelines.
pub mod RunTime;

// Communication

/// Inter-process communication primitives.

/// gRPC server and client for Cocoon extension host communication.
pub mod Vine;

/// Remote procedure call service implementations.
pub mod RPC;

// Services

/// Sidecar process lifecycle: launch, monitor, and restart.
pub mod ProcessManagement;

/// Native TreeView provider for the File Explorer.
pub mod FileSystem;

/// Extension discovery, scanning, and activation.
pub mod ExtensionManagement;

// Commands

/// Native command handlers for file, edit, view, and terminal operations.
pub mod Command;

pub mod Editor;

/// Central command dispatcher routing UI requests to the correct provider.

/// `.code-workspace` file parsing and multi-root workspace support.
pub mod Workspace;

/// Emits a single ISO-timestamped boot banner listing all compiled-in tier
/// values.
pub mod LandFixTier;

/// Binary entry points for desktop and mobile builds.
pub mod Binary;

/// Engine-level interception layer (gated behind TierShim env var).
pub mod Shim;

pub mod Surface;

/// Main entry point for both mobile and desktop builds.
#[allow(unexpected_cfgs)]
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn main() { Binary::Main::Entry::Fn(); }

// What Mountain announces to the store, and how it asks: Mountain needs
// Sky/Pages, the tree Sky's `prepublishOnly` publishes after it builds.
StoreNotice::Notice! {
	Element: "Mountain",
	Needs: [("Sky", "Pages")],
}
