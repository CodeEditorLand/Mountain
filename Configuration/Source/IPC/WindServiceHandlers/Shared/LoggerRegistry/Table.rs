//! # LibraryMountain::IPC::WindServiceHandlers::Shared::LoggerRegistry::Table: logger registry table handlers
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

pub mod VisibilityMap;

pub mod Registry;

pub mod DeregisterFromArguments;

pub mod Deregister;

pub mod List;

pub mod Clear;

pub mod Register;

pub mod RegisterFromArguments;
