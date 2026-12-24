//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Contract: Grove contract handlers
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

pub mod ServiceTTLMs;

pub mod Registry;

pub mod NormalizeRegistration;

pub mod NormalizeServiceType;

pub mod Route;
