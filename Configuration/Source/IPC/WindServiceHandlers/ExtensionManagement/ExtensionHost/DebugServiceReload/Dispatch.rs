//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::DebugServiceReload::Dispatch: reload dispatch
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one dispatch
//!   entry.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each entry.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "Dispatch/Fn.rs"]
pub mod Fn;
