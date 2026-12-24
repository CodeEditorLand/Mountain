//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell: shell and dialog handler index
//!
//! ## Contract
//!
//! - `MUST` declare the shell/dialog handlers: `Open` (external open and dev
//!   tools), `Dialog` (pickers and message boxes), `Install` (shell command
//!   install/uninstall), `Port` (port probes) and `Capture` (screen capture).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Native pickers and message boxes.
pub mod Dialog;

/// Shell command install and uninstall.
pub mod Install;

/// External open, devtools, trash and reveal-in-folder.
pub mod Open;

/// Free port probes.
pub mod Port;

/// Screen capture.
pub mod Capture;
