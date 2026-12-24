//! # LibraryMountain::ApplicationState::DTO::Surface::TreeViewStateDTO::Support: private helpers
//!
//! ## Contract
//!
//! - Declares the private helper modules used by `TreeViewStateDTO`:
//!   `MaxViewIdentifierLength`, `MaxSidecarIdentifierLength`,
//!   `MaxMessageLength`, `MaxTitleLength`, `MaxDescriptionLength` and
//!   `MaxBadgeLength`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one helper.

pub(super) mod MaxViewIdentifierLength;

pub(super) mod MaxSidecarIdentifierLength;

pub(super) mod MaxMessageLength;

pub(super) mod MaxTitleLength;

pub(super) mod MaxDescriptionLength;

pub(super) mod MaxBadgeLength;
