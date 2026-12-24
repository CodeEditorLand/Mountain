//! # LibraryMountain::ApplicationState::DTO::Surface::WebviewStateDTO::Support: private helpers
//!
//! ## Contract
//!
//! - Declares the private helper modules used by `WebviewStateDTO`:
//!   `MaxHandleLength`, `MaxViewTypeLength`, `MaxSidecarIdentifierLength`,
//!   `MaxExtensionIdentifierLength` and `MaxTitleLength`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one helper.

pub(super) mod MaxHandleLength;

pub(super) mod MaxViewTypeLength;

pub(super) mod MaxSidecarIdentifierLength;

pub(super) mod MaxExtensionIdentifierLength;

pub(super) mod MaxTitleLength;
