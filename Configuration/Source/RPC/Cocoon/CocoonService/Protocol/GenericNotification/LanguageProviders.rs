//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::LanguageProviders: provider notifications
//!
//! ## Contract
//!
//! - Declares `Dispatch` and `Register`, the handlers for `register_*_provider`
//!   notifications.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own dispatch and
//!   registration.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// Maps a `register_*_provider` method to its provider type.
pub mod Dispatch;

/// Registers a language feature provider from notification parameters.
pub mod Register;
