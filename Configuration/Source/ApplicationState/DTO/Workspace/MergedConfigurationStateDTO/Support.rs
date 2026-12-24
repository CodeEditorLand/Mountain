//! # LibraryMountain::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Support: private helpers
//!
//! ## Contract
//!
//! - Declares the private helper modules used by `MergedConfigurationStateDTO`:
//!   `MaxConfigurationDepth` and `Test`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one helper.

pub(super) mod MaxConfigurationDepth;

#[cfg(test)]
pub(super) mod Test;
