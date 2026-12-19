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
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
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

/// The Source/Generated/Override path scheme: surface id, manual file,
/// generated file, override file and tile id derived in one place.
pub mod Path;

/// Water-generated tile tree (`Configuration/Generated/`, written by
/// `Water emit <MountainRoot> <water-dir>`): one module per mapped surface
/// with `TILE`/`SURFACE`/`MATCH` consts, plus `Matrix::TILE` (the active
/// `(tile, candidate, match)` table). Gated behind `Water_Generated`: Water
/// owns the tree, and the default build compiles without it.
#[cfg(feature = "Water_Generated")]
pub mod Generated {
	include!("../Generated/Module.rs");

	/// Active tile table emitted by Water
	/// (`Configuration/Generated/Matrix.rs`).
	pub mod Matrix {
		include!("../Generated/Matrix.rs");
	}
}

/// Authored override tree (`Configuration/Override/`): each `<Surface>.rs`
/// replaces the Water-generated file for that surface without touching
/// `Configuration/Generated/` or `Configuration/Source/`. `Module.rs` is the
/// generated-style module index and `Matrix.rs` the override tile table
/// `(tile, candidate, match)`. Gated behind `Water_Override` (which implies
/// `Water_Generated`); with the feature off the tree is not compiled and
/// lookup falls from manual Source straight to Generated.
#[cfg(feature = "Water_Override")]
pub mod Override {
	include!("../Override/Module.rs");

	/// Override tile table (`Configuration/Override/Matrix.rs`).
	pub mod Matrix {
		include!("../Override/Matrix.rs");
	}
}

/// Main entry point for both mobile and desktop builds.
#[allow(unexpected_cfgs)]
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn main() { Binary::Main::Entry::Fn(); }
