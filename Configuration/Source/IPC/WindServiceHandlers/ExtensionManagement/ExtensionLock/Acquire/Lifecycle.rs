//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Acquire::Lifecycle: acquire lifecycle hooks
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one lifecycle
//!   hook.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each hook.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Release_Window;
