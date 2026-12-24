//! # LibraryMountain::Binary::IPC::Process::ProcessCommand: ProcessPolyfill bridge
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
//!
//! ## Contract
//!
//! - Declares the Tauri command modules invoked by Wind's `ProcessPolyfill`:
//!   executable path, platform id, CPU architecture, PID, environment map and
//!   memory info.
//! - `MUST` keep the snake_case command names as the wire identifiers so
//!   renderer `process.*` imports keep working.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each probe.

/// CPU architecture probe (`process_get_arch`).
pub mod Architecture;

/// Executable path probe (`process_get_exec_path`).
pub mod Path;

/// Process memory probe (`process_get_memory_info`).
pub mod Memory;

/// Process ID probe (`process_get_pid`).
pub mod Process;

/// Platform identifier probe (`process_get_platform`).
pub mod Platform;

/// Shell environment probe (`process_get_shell_env`).
pub mod Environment;
