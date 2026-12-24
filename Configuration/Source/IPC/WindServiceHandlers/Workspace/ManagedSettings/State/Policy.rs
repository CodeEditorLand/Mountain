//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::State::Policy: managed-settings policy state handlers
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

pub mod Kind;

pub mod ParseDefaults;

pub mod Controls;

pub mod Managed;

pub mod Definitions;

pub mod Watched;

pub mod NativeValue;
