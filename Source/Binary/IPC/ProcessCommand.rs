//! # ProcessCommand - Wind ProcessPolyfill bridge
//!
//! Tauri commands invoked directly (not through `MountainIPCInvoke`)
//! by Wind's `ProcessPolyfill`. Each command file holds exactly one
//! `#[tauri::command]` whose function name IS the wire identifier
//! (Naming-Convention exception); the snake_case names are required
//! to mirror Node's `process.*` so renderer code that imports
//! `process` keeps working unchanged.
//!
//! Layout (one Tauri command per file):
//! - `Path::process_get_exec_path` - current executable path.
//! - `Platform::process_get_platform` - `darwin` / `win32` /
//!   `linux`.
//! - `Architecture::process_get_arch` - CPU architecture.
//! - `Process::process_get_pid` - running PID.
//! - `Environment::process_get_shell_env` - full environment map.
//! - `Memory::process_get_memory_info` - per-platform `{
//!   private, shared, residentSet }` triple.
//!
//! Schema index: this file declares its children and holds no definition of its own.

pub mod Architecture;

pub mod Path;

pub mod Memory;

pub mod Process;

pub mod Platform;

pub mod Environment;
