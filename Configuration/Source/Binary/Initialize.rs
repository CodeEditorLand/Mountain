//! # Mountain::Binary::Initialize: pre-Tauri startup utilities
//!
//! ## What this is
//!
//! Pre-Tauri startup utilities invoked before the event loop begins:
//! `CLIParse` (typed configuration), `StateBuild` (`MountainState` from disk
//! and defaults), `PortSelector` (available TCP port for IPC) and `LogLevel`
//! (from flags and env).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own startup.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Parse and validate command-line arguments into a typed configuration struct.
pub mod CLIParse;

/// Answer terminal-level `--version` / `--help` queries before boot.
pub mod CLIQuery;

/// Install the process-wide panic hook (stderr + dev-log sink).
pub mod PanicHook;

/// Assemble the initial `MountainState` from disk and defaults.
pub mod StateBuild;

/// Select an available TCP port for the IPC server at startup.
pub mod PortSelector;

/// Resolve the active log level from CLI flags and environment variables.
pub mod LogLevel;
