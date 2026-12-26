//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Install: shell command install handlers
//!
//! ## Contract
//!
//! - `MUST` declare the shell command install handlers: `InstallShellCommand`
//!   and `UninstallShellCommand`.
//! - `Windows` holds the per-user `land.cmd` shim and user `Path` helpers used
//!   by both handlers on Windows.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod InstallShellCommand;

pub mod UninstallShellCommand;

#[cfg(any(target_os = "windows", test))]
pub mod Windows;
