//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Install::InstallShellCommand: CLI wrapper install
//!
//! ## Contract
//!
//! - `Dispatch::Fn::Fn(_Arguments: Vec<Value>) -> Result<Value, String>`:
//!   writes an executable POSIX shell wrapper at `/usr/local/bin/land` that
//!   `exec`s the running executable with its arguments (removing any existing
//!   file at the target first) and returns `true`. No symlink: the wrapper is a
//!   real file and stays valid when the app is replaced or moved. On macOS a
//!   `PermissionDenied` write retries through `osascript` with administrator
//!   privileges, installing the same wrapper with `install -m 755` using
//!   `SH_SRC`/`SH_DST` environment variables and `quoted form of`. On Windows
//!   it writes `land.cmd` (`@echo off` + quoted executable + `%*`) into
//!   `%LOCALAPPDATA%\Programs\Land\bin` and appends that directory to the user
//!   `Path` when missing (via `Install::Windows`).
//! - `MUST` pass paths to AppleScript through environment variables, never
//!   interpolated into script source.
//! - `MUST NOT` treat a failed elevation as success.
//! - Refuses `current_exe` failure when ... returns `Err` with
//!   `"installShellCommand: cannot get exe path: ..."` (mechanism:
//!   `map_err(...)?`).
//! - Refuses a non-permission write failure when ... returns
//!   `Err("installShellCommand: <error>")` (mechanism: `match` arm).
//! - Refuses `PermissionDenied` when ... returns `Err("installShellCommand:
//!   permission denied and elevation failed")` after the macOS elevation
//!   attempt (mechanism: `match` arm and `Status::success`).
//!
//! ## Limits
//!
//! - `_Arguments` is ignored.
//! - Unix writes a POSIX shell wrapper under `/usr/local/bin`; Linux has no
//!   elevation fallback when that directory is not writable. Windows writes a
//!   per-user `.cmd` shim and updates the user `Path` only (already-open shells
//!   keep their old `PATH` until restarted).
//! - Removes whatever exists at the target path (including a regular file)
//!   before writing and does not verify the wrapper runs.
//! - Always returns `true` or `Err`, never `false`.
//!
//! Implementation detail: `Contract::CLIName`, `Contract::CommandDirectory`,
//! `Script::Wrapper_Text`, `Script::Shell_Quote` and `Write::Write` are
//! private helpers used only by `Dispatch::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Contract;

pub mod Script;

pub mod Write;

pub mod Dispatch;
