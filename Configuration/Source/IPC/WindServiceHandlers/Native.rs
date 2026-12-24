//! # LibraryMountain::IPC::WindServiceHandlers::Native: native OS handler index
//!
//! ## Contract
//!
//! - `MUST` declare the native OS handler children: `NativeHost` (window,
//!   clipboard and host atoms), `NativeDialog`, the file-system tiers
//!   (`FileSystem`), the terminal handlers (`Terminal`), the platform default
//!   terminal (`ExternalTerminal`), the keyboard layout channel
//!   (`KeyboardLayout`) and the watcher channel options (`Watcher`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Default terminal per platform (`externalTerminal` channel).
pub mod ExternalTerminal;

pub mod FileSystem;

/// Native keyboard layout (`keyboardLayout` channel).
pub mod KeyboardLayout;

pub mod NativeDialog;

pub mod NativeHost;

pub mod Terminal;

/// Watcher channel options (`watcher`).
pub mod Watcher;
