//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification: generic notifications
//!
//! ## Contract
//!
//! - Declares `Commands`, `Dispatcher`, `LanguageProviders`, `SCM`, `SkyEmit`
//!   and `TerminalResize`, the modules serving the live generic
//!   `send_mountain_notification` RPC (and the same dispatcher from the
//!   `open_channel_from_mountain` stream).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own dispatch and
//!   each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// Handles command registration and unregistration notifications.
pub mod Commands;

/// Routes generic `send_mountain_notification` methods to handlers.
pub mod Dispatcher;

/// Maps `register_*_provider` methods to provider types and registers them.
pub mod LanguageProviders;

/// Handles source-control provider, group and unregistration notifications.
pub mod SCM;

/// Emits `sky://...` events from notifications.
pub mod SkyEmit;

/// Routes the `terminal.resize` notification alias to the terminal resize
/// handler.
pub mod TerminalResize;
