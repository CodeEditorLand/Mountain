//! # LibraryMountain::IPC::WindServiceHandlers::Shared::LoggerRegistry::View: logger registry view handlers
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one handler.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod SetVisibilityFromArguments;

pub mod SetVisibility;

pub mod Visibility;
