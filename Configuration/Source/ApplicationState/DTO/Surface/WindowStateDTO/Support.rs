//! # LibraryMountain::ApplicationState::DTO::Surface::WindowStateDTO::Support: private helpers
//!
//! ## Contract
//!
//! - Declares the private helper modules used by `WindowStateDTO`:
//!   `MinZoomLevel`, `MaxZoomLevel`, `DefaultZoom`, `DefaultFocused`,
//!   `DefaultActive` and `DefaultZoomLevel`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one helper.

pub(super) mod MinZoomLevel;

pub(super) mod MaxZoomLevel;

pub(super) mod DefaultZoom;

pub(super) mod DefaultFocused;

pub(super) mod DefaultActive;

pub(super) mod DefaultZoomLevel;
