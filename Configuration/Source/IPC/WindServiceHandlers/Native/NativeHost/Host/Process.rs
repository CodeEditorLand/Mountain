//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process: host process handlers
//!
//! ## Contract
//!
//! - `MUST` declare the host process handlers: `Exit`, `Quit`, `Relaunch`,
//!   `Reload`, `KillProcess` and `HostMisc`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Exit;

pub mod KillProcess;

pub mod Quit;

pub mod Relaunch;

pub mod Reload;

/// Remaining nativeHost atoms: toasts, zip files, title double-click, probes.
pub mod HostMisc;
