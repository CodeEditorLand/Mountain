//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::Commands: command notifications
//!
//! ## Contract
//!
//! - Declares `RegisterCommand` and `UnregisterCommand`, the notification
//!   handlers for `registerCommand` and `unregisterCommand`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own registration.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// Handles the `registerCommand` notification.
pub mod RegisterCommand;

/// Handles the `unregisterCommand` notification.
pub mod UnregisterCommand;

/// Resolves the sidecar that owns a command notification.
pub mod SideCarOf;
