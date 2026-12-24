//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Install: shell command install handlers
//!
//! ## Contract
//!
//! - `MUST` declare the shell command install handlers: `InstallShellCommand`
//!   and `UninstallShellCommand`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod InstallShellCommand;

pub mod UninstallShellCommand;
