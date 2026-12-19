//! # Mountain::Binary::Initialize: pre-Tauri startup utilities
//!
//! ## Contract
//!
//! - Declares the pre-Tauri startup children: `CLIParse` (workspace folder
//!   resolution), `CLIQuery` (`--version`/`--help`), `PanicHook`, `StateBuild`
//!   (`ApplicationState` construction), `PortSelector` (localhost TCP port) and
//!   `LogLevel` (`RUST_LOG` and build default).
//! - `MUST NOT` hold any executable definition in this file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own startup
//!   surface.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Parse CLI arguments and resolve workspace folders.
pub mod CLIParse;

/// Answer terminal-level `--version` / `--help` queries before boot.
pub mod CLIQuery;

/// Install the process-wide panic hook (stderr + dev-log sink).
pub mod PanicHook;

/// Build the initial `ApplicationState` from the environment and defaults.
pub mod StateBuild;

/// Select an available localhost TCP port for the IPC server at startup.
pub mod PortSelector;

/// Resolve the active log level from `RUST_LOG` and the build default.
pub mod LogLevel;
