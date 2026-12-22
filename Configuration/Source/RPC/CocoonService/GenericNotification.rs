//! # LibraryMountain::RPC::CocoonService::GenericNotification: generic notifications
//!
//! ## Contract
//!
//! - Declares `Commands`, `Dispatcher`, `LanguageProviders` and `SkyEmit`, the
//!   modules serving the legacy `send_mountain_notification` endpoint.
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

/// Routes legacy `send_mountain_notification` methods to handlers.
pub mod Dispatcher;

/// Maps `register_*_provider` methods to provider types and registers them.
pub mod LanguageProviders;

/// Emits `sky://...` events from notifications.
pub mod SkyEmit;
