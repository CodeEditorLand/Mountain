//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Query: Grove query handlers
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

pub mod GetAllServices;

pub mod ServiceID;

pub mod ResultOf;

pub mod Payload;

pub mod NowMs;

pub mod GetServiceInfo;
