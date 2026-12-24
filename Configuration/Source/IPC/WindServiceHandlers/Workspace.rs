//! # LibraryMountain::IPC::WindServiceHandlers::Workspace: workbench workspace channel index
//!
//! ## Contract
//!
//! - `MUST` declare the workbench workspace handlers: `Keybinding`, `History`,
//!   `Navigation`, `Label`, `Lifecycle`, `Notification`, `Themes` and
//!   `ManagedSettings`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod History;

pub mod Keybinding;

pub mod Label;

pub mod Lifecycle;

pub mod ManagedSettings;

pub mod Navigation;

pub mod Notification;

pub mod Themes;
