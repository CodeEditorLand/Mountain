//! # LibraryMountain::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Support: private helpers
//!
//! ## Contract
//!
//! - Declares the private helper modules used by
//!   `ExtensionDescriptionStateDTO`: `MaxExtensionNameLength`,
//!   `MaxVersionLength`, `MaxPublisherLength` and `MaxActivationEvents`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one helper.

pub(super) mod MaxExtensionNameLength;

pub(super) mod MaxVersionLength;

pub(super) mod MaxPublisherLength;

pub(super) mod MaxActivationEvents;
