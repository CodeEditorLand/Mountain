//! # LibraryMountain::ApplicationState::DTO::Surface::OutputChannelStateDTO::Support: private helpers
//!
//! ## Contract
//!
//! - Declares the private helper modules used by `OutputChannelStateDTO`:
//!   `MaxChannelNameLength`, `MaxLanguageIDLength`, `MaxBufferSize` and
//!   `FormatBytes`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one helper.

pub(super) mod MaxChannelNameLength;

pub(super) mod MaxLanguageIDLength;

pub(super) mod MaxBufferSize;

pub(super) mod FormatBytes;
