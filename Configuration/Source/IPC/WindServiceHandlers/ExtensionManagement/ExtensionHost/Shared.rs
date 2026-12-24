//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::Shared: extension-host shared helpers
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one shared helper.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod DefaultSideCar;

pub mod SideCarOf;
