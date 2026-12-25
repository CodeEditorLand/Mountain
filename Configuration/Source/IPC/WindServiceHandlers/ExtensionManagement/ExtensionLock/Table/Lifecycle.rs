//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Lifecycle: lock table lifecycle
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one lifecycle
//!   step.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each step.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod GrantNext;

pub mod DropState;

pub mod Release_Window;
